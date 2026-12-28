mod server;

use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use hytte_client::types::{Email, LoginRequest};
use hytte_client::{Client, own_zone};
use hytte_desktop_core::Socket;
use jiff::{Timestamp, ToSpan};
use rune::{A11yAuditOptions, A11yAuditRule, ElementInfo, Env, Key, KeyEvent, Mods};
use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::state::View;
use server::{CHOIR, CONCERT as CONCERT_ID, HOME, INVITE, NEWS, Server, WORK};

const SIZES: [(f32, f32); 4] = [MIN_SIZE, (1100.0, 700.0), SIZE, (1920.0, 1080.0)];
const FRAME: f64 = 1.0 / 60.0;
const CONCERT: &str = "Concert in the lighthouse";

struct Bench {
    rt: rune::Runtime<State>,
    server: Server,
    _folder: TempDir,
}

impl Bench {
    fn new(size: (f32, f32), logged_in: bool) -> Self {
        let server = Server::start(own_zone().local(Timestamp::now()).date());
        let folder = tempfile::tempdir().expect("folder");
        let place = Place::new(folder.path().to_owned());
        let runtime = Runtime::new().expect("runtime");
        let daemon = runtime.block_on(async {
            let client = Arc::new(Client::open(&place.database()).expect("client"));
            if logged_in {
                let request = LoginRequest {
                    email: Email("ada@example.org".to_owned()),
                    password: "correct-horse".to_owned(),
                };
                let login = client.log_in(server.address.clone(), &request);
                login.await.expect("login");
            }
            let socket = Socket::bind(&place).expect("socket");
            tokio::spawn(socket.serve(client));
            Daemon::connect_or_start(&place).await.expect("daemon")
        });
        let mut rt = app(runtime, place, daemon).headless_runtime(size, Env::default());
        rt.frame(0.0);
        rt.state.link().follow();
        Self {
            rt,
            server,
            _folder: folder,
        }
    }

    fn act(&mut self, act: impl FnOnce(&mut State)) {
        self.rt.update(|s, _| act(s));
        self.settle();
    }

    fn settle(&mut self) {
        self.rt.frame(FRAME);
        self.rt.settle_all();
        self.rt.frame(FRAME);
    }

    fn wait_until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..500 {
            self.settle();
            if done(self) {
                return;
            }
            sleep(Duration::from_millis(10));
        }
        panic!("{what} did not happen");
    }

    fn write(&mut self, text: &str) {
        for letter in text.chars() {
            self.press(Key::Text(letter.to_string()));
        }
    }

    fn press(&mut self, key: Key) {
        self.rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        self.settle();
    }

    fn click(&mut self, key: &str) {
        self.rt.update(|_, tx| tx.scroll_into_view(key));
        self.settle();
        self.rt.click(key);
        self.settle();
    }

    fn shows(&self, content: &str) -> bool {
        let mut elements = self.rt.elements().into_iter();
        elements.any(|element| element.text.is_some_and(|text| text.contains(content)))
    }

    fn open(&mut self, title: &str) {
        let find = |s: &State| {
            let mut events = s.occurrences.iter();
            events
                .find(|event| s.phrases.title(event) == title)
                .map(hytte_client::Occurrence::id)
        };
        self.act(|s| {
            let id = find(s).expect("event");
            s.open(id);
        });
    }

    fn is_open(&self, key: &str) -> bool {
        let mut elements = self.rt.elements().into_iter();
        elements.any(|element| element.key.as_deref() == Some(key))
    }

    fn problems(&self, (width, _): (f32, f32)) -> Vec<String> {
        let options = A11yAuditOptions::new().disable(A11yAuditRule::LabelInNameMismatch);
        let audit = self.rt.a11y_audit_with(&options).into_iter().map(|issue| {
            format!(
                "{:?} {:?} {}: {}",
                issue.rule, issue.key, issue.role, issue.detail
            )
        });
        let outside = self.controls().into_iter().filter_map(|control| {
            let [x, _, control_width, _] = control.rect;
            let fits = x > -0.5 && x + control_width < width + 0.5;
            (!fits).then(|| format!("{:?} is outside: {:?}", control.key, control.rect))
        });
        audit.chain(outside).collect()
    }

    fn controls(&self) -> Vec<ElementInfo> {
        let elements = self.rt.elements().into_iter();
        elements.filter(|element| element.focusable).collect()
    }
}

#[test]
fn every_view_is_accessible_and_fits_the_window() {
    let mut problems = Vec::new();
    for size in SIZES {
        let mut bench = Bench::new(size, true);
        for view in View::ALL {
            for opened in [false, true] {
                bench.act(|s| {
                    s.switch_to(view);
                    s.close_event();
                });
                if opened {
                    bench.open(CONCERT);
                    bench.wait_until("loading the members", |bench| bench.shows("Bo"));
                }
                let found = bench.problems(size).into_iter();
                problems
                    .extend(found.map(|problem| format!("{size:?} {view:?} {opened} {problem}")));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn logging_in_shows_the_calendar() {
    let mut bench = Bench::new(SIZE, false);
    assert!(
        bench.problems(SIZE).is_empty(),
        "{:?}",
        bench.problems(SIZE)
    );
    let server = bench.server.address.to_string();
    for (field, content) in [
        ("server", server.as_str()),
        ("email", "ada@example.org"),
        ("password", "wrong"),
    ] {
        bench.click(field);
        bench.write(content);
    }
    bench.press(Key::Enter);
    bench.wait_until("refusing the password", |bench| {
        bench.shows("The email or password is wrong.")
    });

    bench.click("password");
    for _ in "wrong".chars() {
        bench.press(Key::Backspace);
    }
    bench.write("correct-horse");
    bench.press(Key::Enter);
    bench.wait_until("logging in", |bench| bench.shows("Choir"));
    assert!(bench.shows(CONCERT) || bench.shows("more"));
}

#[test]
fn an_answer_reaches_the_server_and_the_sheet() {
    let mut bench = Bench::new(SIZE, true);
    bench.open(CONCERT);
    bench.wait_until("loading the members", |bench| bench.shows("Bo"));
    bench.click(&format!("answer-yes-{CONCERT_ID}"));
    let answered = bench.rt.state.phrases.texts.event.answered.yes;
    bench.wait_until("answering", |bench| bench.shows(answered));
    let written = bench.server.written();
    assert_eq!(
        written.last().map(|(_, body)| body),
        Some(&json!({"answer": "yes"}))
    );
}

#[test]
fn a_hidden_calendar_hides_its_events() {
    let mut bench = Bench::new(SIZE, true);
    bench.act(|s| s.switch_to(View::Agenda));
    assert!(bench.shows("Meeting 0"));
    bench.click(&format!("calendar-{WORK}"));
    assert!(!bench.shows("Meeting 0"));
    assert!(bench.shows(CONCERT));
    bench.click(&format!("calendar-{WORK}"));
    assert!(bench.shows("Meeting 0"));
}

#[test]
fn a_folded_project_hides_its_calendars() {
    let mut bench = Bench::new(SIZE, true);
    assert!(bench.shows("Concerts"));
    bench.click(&format!("fold-{CHOIR}"));
    assert!(!bench.shows("Concerts"));
    assert!(bench.shows("Home"));
    assert!(
        bench
            .rt
            .state
            .data
            .preferences
            .shows(HOME.parse().expect("id"))
    );
}

#[test]
fn keys_move_through_the_calendar() {
    let mut bench = Bench::new(SIZE, true);
    let today = bench.rt.state.today();
    bench.write("w");
    bench.press(Key::Right);
    assert_eq!(bench.rt.state.view, View::Week);
    assert_eq!(bench.rt.state.day, today + 7.days());
    bench.write("t");
    assert_eq!(bench.rt.state.day, today);
}

#[test]
fn a_full_day_opens_all_its_events() {
    let mut bench = Bench::new(SIZE, true);
    let today = bench.rt.state.today();
    bench.click(&format!("more-{today}"));
    for index in 0..10 {
        assert!(bench.shows(&format!("Meeting {index}")));
    }
    assert!(
        bench.problems(SIZE).is_empty(),
        "{:?}",
        bench.problems(SIZE)
    );
    bench.press(Key::Escape);
    assert!(bench.rt.state.dialog.is_none());
}

#[test]
fn a_sentence_becomes_an_event_that_can_be_undone() {
    let mut bench = Bench::new(SIZE, true);
    bench.write("n");
    bench.write("Coffee with Mira tomorrow 15:30");
    let tomorrow = bench.rt.state.today() + 1.day();
    assert!(bench.shows(&bench.rt.state.phrases.dates.long_day(tomorrow)));
    assert!(
        bench.problems(SIZE).is_empty(),
        "{:?}",
        bench.problems(SIZE)
    );
    bench.press(Key::Enter);
    bench.wait_until("creating the event", |bench| bench.shows("Added to"));

    let (request, event) = bench.server.written().pop().expect("a request");
    assert_eq!(request, "POST /events");
    assert_eq!(event["title"], "Coffee with Mira");
    let start = &event["schedule"]["span"]["start"]["local"];
    assert_eq!(start, &json!(format!("{tomorrow}T15:30:00")));

    bench.click("undo");
    bench.wait_until("undoing", |bench| {
        let written = bench.server.written().into_iter();
        written
            .rev()
            .any(|(request, _)| request.starts_with("DELETE /events/"))
    });
}

#[test]
fn typed_times_move_the_event() {
    let mut bench = Bench::new(SIZE, true);
    let today = bench.rt.state.today();
    bench.write("n");
    bench.write("Lunch");
    bench.click("all-day-event");
    bench.click("start-time");
    bench.press(Key::End);
    for _ in "15:00".chars() {
        bench.press(Key::Backspace);
    }
    bench.write("1215");
    bench.press(Key::Enter);
    bench.wait_until("creating the event", |bench| bench.shows("Added to"));
    let (_, event) = bench.server.written().pop().expect("a request");
    let span = &event["schedule"]["span"];
    assert_eq!(span["start"]["local"], format!("{today}T12:15:00"));
    assert_eq!(span["end"]["local"], format!("{today}T13:15:00"));
}

#[test]
fn a_repeating_event_asks_which_ones_to_change() {
    let mut bench = Bench::new(SIZE, true);
    bench.open("Standup");
    bench.click("edit");
    bench.write("!");
    bench.press(Key::Enter);
    assert!(bench.shows("Which ones do you want to change?"));
    bench.click("scope-This");
    bench.wait_until("saving", |bench| bench.shows("Saved"));
    let (request, changes) = bench.server.written().pop().expect("a request");
    assert!(request.starts_with("PATCH /events/") && request.contains("/occurrences/"));
    assert_eq!(changes, json!({"title": "Standup!"}));
}

#[test]
fn a_deleted_event_can_be_restored() {
    let mut bench = Bench::new(SIZE, true);
    bench.open("Meeting 1");
    bench.click("delete");
    assert!(bench.shows("Delete this event?"));
    assert!(
        bench.problems(SIZE).is_empty(),
        "{:?}",
        bench.problems(SIZE)
    );
    bench.click("confirm");
    bench.wait_until("deleting", |bench| bench.shows("Moved to the trash"));
    assert!(!bench.is_open("close-event"));
    bench.click("undo");
    bench.wait_until("restoring", |bench| {
        let written = bench.server.written();
        written
            .last()
            .is_some_and(|(request, _)| request.ends_with("/restore"))
    });
}

#[test]
fn every_field_of_the_editor_is_accessible_and_fits() {
    for size in SIZES {
        let mut bench = Bench::new(size, true);
        bench.open(CONCERT);
        bench.wait_until("loading the members", |bench| bench.shows("Bo"));
        bench.click("edit");
        bench.click("audience-1");
        for (field, choice) in [("repeats", "choice-1"), ("repeat-end", "choice-2")] {
            bench.click(field);
            assert!(
                bench.problems(size).is_empty(),
                "{:?}",
                bench.problems(size)
            );
            bench.click(choice);
        }
        bench.click("start-day");
        assert!(bench.is_open("popup"));
        bench.click("month-forward");
        assert!(
            bench.problems(size).is_empty(),
            "{:?}",
            bench.problems(size)
        );
        bench.press(Key::Escape);
        assert!(!bench.is_open("popup"));
        assert!(bench.is_open("save"));
        assert!(
            bench.problems(size).is_empty(),
            "{:?}",
            bench.problems(size)
        );
    }
}

#[test]
fn the_inbox_answers_invites_and_marks_news_as_read() {
    let mut bench = Bench::new(SIZE, true);
    assert_eq!(bench.rt.state.data.copy.inbox_count(), 3);
    bench.click("inbox");
    assert!(bench.shows("Mira invited you to join Garden"));
    assert!(bench.shows("Bo invited you"));
    assert!(bench.shows("Bo moved Concert in the lighthouse"));
    bench.wait_until("marking the news as read", |bench| {
        bench.rt.state.data.copy.inbox_count() == 2
    });

    bench.click(&format!("Accept-{INVITE}"));
    bench.wait_until("accepting", |bench| !bench.shows("Garden"));
    let (request, _) = bench.server.written().pop().expect("a request");
    assert_eq!(request, format!("POST /project-invites/{INVITE}/accept"));

    bench.click(&format!("news-{NEWS}"));
    assert!(bench.is_open("close-event"));
    assert!(bench.shows("Meeting 0"));
}

#[test]
fn a_password_changes_only_with_the_current_one() {
    let mut bench = Bench::new(SIZE, true);
    bench.click("settings");
    let change = |bench: &mut Bench, current: &str| {
        bench.click("form-0");
        bench.write(current);
        bench.click("form-1");
        bench.write("battery-staple");
        bench.press(Key::Enter);
    };
    change(&mut bench, "wrong");
    bench.wait_until("refusing", |bench| {
        bench.shows("Your current password is wrong.")
    });
    bench.click("form-0");
    for _ in "wrong".chars() {
        bench.press(Key::Backspace);
    }
    bench.write("correct-horse");
    bench.press(Key::Enter);
    bench.wait_until("changing", |bench| bench.shows("Your password is changed."));
    let (_, change) = bench.server.written().pop().expect("a request");
    assert_eq!(change["newPassword"], "battery-staple");
}

#[test]
fn logging_out_returns_to_the_login() {
    let mut bench = Bench::new(SIZE, true);
    bench.click("settings");
    bench.click("log-out");
    bench.wait_until("logging out", |bench| bench.is_open("log-in"));
}

#[test]
fn escape_leaves_a_page() {
    let mut bench = Bench::new(SIZE, true);
    bench.click("settings");
    assert!(!bench.shows("Meeting 0"));
    bench.press(Key::Escape);
    assert!(bench.shows("Meeting 0"));
}

#[test]
fn every_page_is_accessible_and_fits() {
    for size in SIZES {
        let mut bench = Bench::new(size, true);
        for page in ["inbox", "settings"] {
            bench.click(page);
            let problems = bench.problems(size);
            assert!(problems.is_empty(), "{page} at {size:?}: {problems:?}");
        }
    }
}
