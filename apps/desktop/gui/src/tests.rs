mod server;

use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use hytte_client::types::{Email, LoginRequest};
use hytte_client::{Client, Headers, own_zone};
use hytte_desktop_core::Socket;
use jiff::{Timestamp, ToSpan};
use rune::{A11yAuditOptions, A11yAuditRule, ElementInfo, Env, Key, KeyEvent, LaunchArgs, Mods};
use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::pages::Page;
use crate::state::{Dialog, View};
use server::{
    ACCOUNT, ADA, BO, CHOIR, CONCERT as CONCERT_ID, CONCERTS, CREATED, FEED, GARDEN, HOME, INVITE,
    NEWS, Server, WORK,
};

const NARROW: (f32, f32) = (1100.0, 700.0);
const SIZES: [(f32, f32); 5] = [MIN_SIZE, (930.0, 700.0), NARROW, SIZE, (1920.0, 1080.0)];
const FRAME: f64 = 1.0 / 60.0;
const CONCERT: &str = "Concert in the lighthouse";

struct Bench {
    rt: rune::Runtime<State>,
    server: Server,
    _folder: TempDir,
}

impl Bench {
    fn start(size: (f32, f32), logged_in: bool) -> Self {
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
                let login = client.log_in(server.address.clone(), Headers::default(), &request);
                login.await.expect("login");
            }
            let socket = Socket::bind(&place).expect("socket");
            tokio::spawn(socket.serve(client));
            Daemon::connect_or_start(&place).await.expect("daemon")
        });
        let mut rt = app(runtime, place, daemon, None).headless_runtime(size, Env::default());
        rt.frame(0.0);
        rt.state.link().follow();
        Self {
            rt,
            server,
            _folder: folder,
        }
    }

    fn new(size: (f32, f32), logged_in: bool) -> Self {
        let mut bench = Self::start(size, logged_in);
        if logged_in {
            bench.press(Key::Escape);
        }
        bench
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

    fn enter_server(&mut self) {
        let server = self.server.address.to_string();
        self.click("server");
        self.write(&server);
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

    fn place(&self, key: &str) -> [f32; 4] {
        let mut elements = self.rt.elements().into_iter();
        let element = elements.find(|element| element.key.as_deref() == Some(key));
        element.expect("element").rect
    }

    fn typed_width(&mut self, key: &str) -> f32 {
        self.click(key);
        let mut elements = self.rt.elements().into_iter();
        let field = elements.find(|element| element.key.as_deref() == Some(key));
        let field = field.expect("field");
        field.caret.expect("caret")[0] - field.rect[0]
    }

    fn top(&self, key: &str) -> f32 {
        let [_, top, ..] = self.place(key);
        top
    }

    fn drag(&mut self, from: &str, to: &str) {
        let [from, to] = [from, to].map(|key| {
            let [x, y, width, height] = self.place(key);
            (x + width / 2.0, y + height / 2.0)
        });
        self.rt.pointer_move(from.0, from.1);
        self.rt.pointer_down(from.0, from.1);
        for part in [0.5, 1.0] {
            let x = (to.0 - from.0).mul_add(part, from.0);
            let y = (to.1 - from.1).mul_add(part, from.1);
            self.rt.pointer_move(x, y);
            self.settle();
        }
        self.rt.pointer_up(to.0, to.1);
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

    fn open_concert(&mut self) {
        self.open(CONCERT);
        let choir = CHOIR.parse().expect("id");
        self.wait_until("loading the members", |bench| {
            bench.rt.state.members.contains_key(&choir)
        });
    }

    fn open_project(&mut self) {
        self.act(|s| s.go_to(Page::Project(CHOIR.parse().expect("id"))));
        self.wait_until("loading the project", |bench| {
            bench.shows("mira@example.org") && bench.shows("Old rehearsal") && bench.shows("Bo")
        });
    }

    fn open_settings(&mut self) {
        self.act(|s| s.go_to(Page::Settings));
        self.wait_until("loading the settings", |bench| {
            bench.shows("Holidays") && bench.shows("ada@example.com")
        });
    }

    fn open_admin(&mut self) {
        self.act(|s| s.go_to(Page::Admin));
        self.wait_until("loading the admin page", |bench| {
            [
                "Bo",
                "Invite link",
                "Garden",
                "Project owners may",
                "How to create",
            ]
            .iter()
            .all(|content| bench.shows(content))
        });
    }

    fn follow(&mut self, link: &str) {
        self.rt.update(|s, tx| destination::open(s, link, tx));
        self.settle();
    }

    fn drop_file(&mut self, file: &std::path::Path) {
        let middle = (SIZE.0 / 2.0, SIZE.1 / 2.0);
        self.rt.drop_files(vec![file.to_owned()], Some(middle));
        self.settle();
        self.settle();
    }

    fn assert_accessible(&self, size: (f32, f32), what: &str) {
        let problems = self.problems(size);
        assert!(problems.is_empty(), "{what} at {size:?}: {problems:?}");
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
                    bench.open_concert();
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
    bench.assert_accessible(SIZE, "window");
    bench.enter_server();
    bench.press(Key::Enter);
    bench.wait_until("finding the server", |bench| bench.is_open("log-in"));
    bench.assert_accessible(SIZE, "login");
    bench.write("ada@example.org");
    bench.click("password");
    bench.write("wrong");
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
fn a_password_is_shown_on_request() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_settings();
    bench.click("page-0");
    bench.write("iiiiiiiiii");
    let masked = bench.typed_width("page-0");
    bench.click("reveal-page-0");
    assert!(bench.typed_width("page-0") < masked);
    bench.assert_accessible(SIZE, "settings");
    bench.click("reveal-page-0");
    assert_eq!(bench.typed_width("page-0"), masked);
}

#[test]
fn an_answer_reaches_the_server_and_the_sheet() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_concert();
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
    let concerts = format!("calendar-{CONCERTS}");
    assert!(bench.is_open(&concerts));
    bench.click(&format!("fold-{CHOIR}"));
    assert!(!bench.is_open(&concerts));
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
fn panels_open_and_close_from_the_same_place() {
    for size in SIZES {
        let mut bench = Bench::new(size, true);
        for panel in ["toggle-sidebar", "toggle-agenda"] {
            let place = bench.place(panel);
            for _ in 0..2 {
                bench.click(panel);
                assert_eq!(bench.place(panel), place);
                bench.assert_accessible(size, panel);
            }
        }
    }
}

#[test]
fn a_narrow_window_gives_the_space_to_the_panel_opened_last() {
    let mut bench = Bench::new(MIN_SIZE, true);
    let work = format!("calendar-{WORK}");
    let agenda = bench.rt.state.phrases.texts.calendar.next;
    assert!(bench.shows(agenda) && !bench.is_open(&work));
    bench.write("s");
    assert!(!bench.shows(agenda) && bench.is_open(&work));
    bench.write("s");
    assert!(bench.shows(agenda) && !bench.is_open(&work));
    bench.write("d");
    assert!(!bench.shows(agenda));
}

#[test]
fn an_event_opens_in_place_of_the_agenda() {
    let mut bench = Bench::new(NARROW, true);
    let main = bench.place("main");
    bench.open_concert();
    assert_eq!(bench.place("main"), main);
    assert!(!bench.is_open("sheet-backdrop") && !bench.is_open("toggle-agenda"));
    bench.click("close-event");
    assert!(bench.is_open("toggle-agenda"));
    bench.write("d");
    bench.open_concert();
    assert!(bench.is_open("sheet-backdrop"));
}

#[test]
fn the_agenda_opens_again_after_the_agenda_view() {
    for view in ["w", "m"] {
        let mut bench = Bench::new(SIZE, true);
        let side = bench.place("side");
        bench.write("a");
        bench.rt.key(KeyEvent {
            key: Key::Text(view.to_owned()),
            mods: Mods::default(),
        });
        for _ in 0..60 {
            bench.rt.frame(FRAME);
        }
        assert_eq!(bench.place("side"), side, "{view}");
    }
}

#[test]
fn a_day_in_a_narrow_month_opens_beside_the_agenda() {
    let mut bench = Bench::new(MIN_SIZE, true);
    let today = bench.rt.state.today();
    let agenda = format!("upcoming-{today}");
    let tomorrow = today + 1.day();
    bench.click(&format!("day-{tomorrow}"));
    assert!(matches!(bench.rt.state.dialog, Some(Dialog::Day(day)) if day == tomorrow));
    assert!(bench.is_open(&agenda));
    bench.assert_accessible(MIN_SIZE, "window");
    bench.press(Key::Escape);
    bench.press(Key::Right);
    assert!(bench.is_open(&agenda));
}

#[test]
fn a_day_in_a_narrow_month_is_listed_below_without_the_agenda() {
    let mut bench = Bench::new(MIN_SIZE, true);
    bench.write("d");
    let tomorrow = bench.rt.state.today() + 1.day();
    bench.click(&format!("day-{tomorrow}"));
    assert!(bench.is_open(&format!("upcoming-{tomorrow}")));
    assert!(bench.rt.state.dialog.is_none());
}

#[test]
fn a_narrow_week_shows_and_steps_three_days() {
    let mut bench = Bench::new(MIN_SIZE, true);
    let today = bench.rt.state.today();
    bench.write("w");
    assert!(bench.is_open(&format!("create-{}", today + 2.days())));
    assert!(!bench.is_open(&format!("create-{}", today + 3.days())));
    bench.press(Key::Right);
    assert_eq!(bench.rt.state.day, today + 3.days());
}

#[test]
fn a_full_day_opens_all_its_events() {
    let mut bench = Bench::new(SIZE, true);
    let today = bench.rt.state.today();
    bench.click(&format!("more-{today}"));
    for index in 0..10 {
        assert!(bench.shows(&format!("Meeting {index}")));
    }
    bench.assert_accessible(SIZE, "window");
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
    bench.assert_accessible(SIZE, "window");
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
    bench.assert_accessible(SIZE, "window");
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
        bench.open_concert();
        bench.click("edit");
        bench.click("audience-1");
        for (field, choice) in [("repeats", "choice-1"), ("repeat-end", "choice-2")] {
            bench.click(field);
            bench.assert_accessible(size, "window");
            bench.click(choice);
        }
        bench.click("start-day");
        assert!(bench.is_open("popup"));
        bench.click("month-forward");
        bench.assert_accessible(size, "window");
        bench.press(Key::Escape);
        assert!(!bench.is_open("popup"));
        assert!(bench.is_open("save"));
        bench.assert_accessible(size, "window");
    }
}

#[test]
fn opening_the_window_asks_about_a_project_invite() {
    for size in SIZES {
        let mut bench = Bench::start(size, true);
        assert!(bench.shows("Mira invited you to join Garden"));
        bench.assert_accessible(size, "invite");
        bench.press(Key::Escape);
        assert!(!bench.shows("Mira invited you to join Garden"));
    }
    let mut bench = Bench::start(SIZE, true);
    bench.click(&format!("Accept-{INVITE}"));
    bench.wait_until("accepting", |bench| !bench.shows("Garden"));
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
    bench.open_settings();
    let change = |bench: &mut Bench, current: &str| {
        bench.click("page-0");
        bench.write(current);
        bench.click("page-1");
        bench.write("battery-staple");
        bench.press(Key::Enter);
    };
    change(&mut bench, "wrong");
    bench.wait_until("refusing", |bench| {
        bench.shows("Your current password is wrong.")
    });
    bench.click("page-0");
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
    bench.open_settings();
    bench.click("log-out");
    bench.wait_until("logging out", |bench| bench.is_open("next"));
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
            bench.assert_accessible(size, page);
        }
        bench.open_project();
        bench.assert_accessible(size, "project");
    }
}

#[test]
fn every_dialog_of_a_project_is_accessible_and_fits() {
    for size in SIZES {
        let mut bench = Bench::new(size, true);
        bench.open_settings();
        bench.click("settings-new-project");
        bench.assert_accessible(size, "new project");
        bench.press(Key::Escape);
        bench.open_project();
        let remove = format!("remove-{BO}");
        let calendar = format!("edit-calendar-{CONCERTS}");
        for dialog in [
            "new-calendar",
            &calendar,
            "invite",
            "delete-project",
            &remove,
        ] {
            bench.click(dialog);
            assert!(bench.is_open("dialog"));
            bench.assert_accessible(size, dialog);
            bench.press(Key::Escape);
            assert!(!bench.is_open("dialog"));
        }
    }
}

#[test]
fn a_new_calendar_keeps_its_color_and_reminders() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_project();
    bench.click("new-calendar");
    bench.click("dialog-0");
    bench.write("Tours");
    bench.click("color-#2f9e5c");
    bench.click("remind-false-30");
    bench.click("dialog-submit");
    bench.wait_until("creating", |bench| !bench.is_open("dialog"));
    let written = bench.server.written();
    let [.., (create, details), (set, preferences)] = &written[..] else {
        panic!("two requests expected");
    };
    assert_eq!(create, &format!("POST /projects/{CHOIR}/calendars"));
    assert_eq!(details, &json!({"color": "#2f9e5c", "name": "Tours"}));
    assert_eq!(
        set,
        &format!("PUT /projects/{CHOIR}/calendars/{CREATED}/preferences")
    );
    assert_eq!(
        preferences["reminders"],
        json!({"allDay": [], "timed": [30]})
    );
}

#[test]
fn an_invite_without_an_account_shows_a_link() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_project();
    bench.click("invite");
    bench.click("dialog-0");
    bench.write("nobody");
    bench.press(Key::Enter);
    assert_eq!(bench.server.written(), []);
    bench.write("@example.org");
    bench.click("invite-role");
    bench.click("choice-0");
    bench.click("dialog-submit");
    bench.wait_until("inviting", |bench| bench.shows("/invite#secret"));
    let (_, invite) = bench.server.written().pop().expect("a request");
    assert_eq!(
        invite,
        json!({"email": "nobody@example.org", "role": "viewer"})
    );
    bench.click("copy-link");
    assert!(bench.shows("Copied"));
}

#[test]
fn a_member_gets_another_role() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_project();
    bench.click(&format!("role-{BO}"));
    bench.click("choice-0");
    bench.wait_until("changing", |bench| !bench.server.written().is_empty());
    let (request, change) = bench.server.written().pop().expect("a request");
    assert_eq!(request, format!("PATCH /projects/{CHOIR}/members/{BO}"));
    assert_eq!(change, json!({"role": "viewer"}));
}

#[test]
fn a_project_can_leave_the_sidebar() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_project();
    let fold = format!("fold-{CHOIR}");
    bench.click("sidebar-shown");
    assert!(!bench.is_open(&fold));
    bench.wait_until("saving", |bench| !bench.server.written().is_empty());
    bench.click("sidebar-shown");
    assert!(bench.is_open(&fold));
}

#[test]
fn an_event_gets_its_own_reminders() {
    let mut bench = Bench::new(SIZE, true);
    bench.open(CONCERT);
    assert!(bench.shows("No reminder"));
    bench.click("reminders");
    bench.click("remind-false-60");
    bench.click("save");
    bench.wait_until("saving", |bench| !bench.is_open("dialog"));
    let (request, reminders) = bench.server.written().pop().expect("a request");
    assert_eq!(request, format!("PUT /events/{CONCERT_ID}/reminders"));
    assert_eq!(reminders, json!([60]));
}

#[test]
fn search_finds_events_and_opens_them() {
    let mut bench = Bench::new(SIZE, true);
    bench.write("/");
    bench.write("lighthouse");
    assert!(bench.shows(CONCERT));
    assert!(!bench.shows("No events found"));
    bench.press(Key::Down);
    bench.press(Key::Enter);
    assert!(!bench.is_open("dialog"));
    assert!(bench.is_open("close-event"));
    assert!(bench.shows("Sound check at five"));
}

#[test]
fn filters_narrow_the_search() {
    let mut bench = Bench::new(SIZE, true);
    bench.write("d");
    bench.click("search");
    bench.click("filters");
    bench.click(&format!("only-{WORK}"));
    assert!(bench.shows("Meeting 0"));
    bench.click("repetition");
    bench.click("choice-1");
    let found = |bench: &Bench, title| {
        let mut elements = bench.rt.elements().into_iter();
        elements.any(|element| {
            let is_tile = element.key.is_some_and(|key| key.starts_with("tile-"));
            is_tile && element.label.is_some_and(|label| label == title)
        })
    };
    assert!(found(&bench, "Standup"));
    assert!(!found(&bench, "Meeting 0"));
    bench.click("clear-filters");
    assert!(!found(&bench, "Standup"));
}

#[test]
fn search_is_accessible_and_fits() {
    for size in SIZES {
        let mut bench = Bench::new(size, true);
        bench.click("search");
        bench.write("e");
        bench.click("filters");
        bench.wait_until("loading the members", |bench| {
            !bench.rt.state.members.is_empty()
        });
        for filter in ["person", "answer", "repetition"] {
            bench.click(filter);
            bench.assert_accessible(size, filter);
            bench.click("choice-1");
        }
        bench.click("from");
        bench.assert_accessible(size, "from");
    }
}

#[test]
fn subscribing_needs_a_calendar_address() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_settings();
    bench.click("subscribe");
    bench.write("https://example.org");
    bench.click("dialog-1");
    bench.write("Moon");
    bench.click("dialog-submit");
    bench.wait_until("refusing", |bench| {
        bench.shows("There is no calendar at this address.")
    });
    bench.click("dialog-0");
    bench.write("/moon.ics");
    bench.click("dialog-submit");
    bench.wait_until("subscribing", |bench| !bench.is_open("dialog"));
    let (request, subscription) = bench.server.written().pop().expect("a request");
    assert_eq!(request, "POST /subscriptions");
    assert_eq!(subscription["address"], "https://example.org/moon.ics");
    assert_eq!(subscription["name"], "Moon");
}

#[test]
fn a_subscription_is_shown_in_a_project() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_settings();
    bench.click(&format!("subscription-{FEED}"));
    bench.click(&format!("access-{CHOIR}"));
    assert!(!bench.is_open("choice-3"));
    bench.click("choice-1");
    bench.wait_until("linking", |bench| !bench.server.written().is_empty());
    let (request, link) = bench.server.written().pop().expect("a request");
    assert_eq!(
        request,
        format!("PUT /subscriptions/{FEED}/projects/{CHOIR}")
    );
    assert_eq!(link, json!({"access": "busy"}));
}

#[test]
fn a_google_calendar_can_be_added() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_settings();
    bench.click(&format!("google-{ACCOUNT}"));
    bench.wait_until("loading the calendars", |bench| bench.shows("Family"));
    bench.click("google-calendar-family");
    bench.wait_until("adding", |bench| !bench.server.written().is_empty());
    let (request, calendar) = bench.server.written().pop().expect("a request");
    assert_eq!(
        request,
        format!("POST /google/accounts/{ACCOUNT}/calendars")
    );
    assert_eq!(calendar, json!({"calendarId": "family"}));
}

#[test]
fn a_google_login_ends_in_the_window() {
    let mut bench = Bench::new(SIZE, true);
    bench.follow("hytte://connect-google?state=app.secret&code=4%2F0A");
    bench.wait_until("connecting", |bench| bench.shows("Family"));
    let (request, login) = bench.server.written().pop().expect("a request");
    assert_eq!(request, "POST /google/accounts");
    assert_eq!(login, json!({"state": "app.secret", "code": "4/0A"}));
}

#[test]
fn a_google_login_without_access_is_explained() {
    let mut bench = Bench::new(SIZE, true);
    bench.follow("hytte://connect-google?state=app.secret&error=access_denied");
    assert!(bench.shows("The Google account is not connected."));
    bench.follow("hytte://connect-google?state=app.secret&code=partial");
    bench.wait_until("refusing", |bench| bench.shows("Hytte needs access"));
}

#[test]
fn subscriptions_and_google_are_accessible_and_fit() {
    for size in SIZES {
        let mut bench = Bench::new(size, true);
        bench.open_settings();
        bench.assert_accessible(size, "settings");
        for dialog in [
            "subscribe".to_owned(),
            format!("subscription-{FEED}"),
            format!("google-{ACCOUNT}"),
        ] {
            bench.click(&dialog);
            bench.wait_until("opening", |bench| bench.is_open("dialog"));
            bench.assert_accessible(size, &dialog);
            bench.act(|s| s.dialog = None);
        }
    }
}

#[test]
fn an_admin_changes_roles_but_stays_admin() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_admin();
    bench.click(&format!("role-{BO}"));
    bench.click("choice-1");
    bench.wait_until("changing", |bench| !bench.server.written().is_empty());
    let (request, change) = bench.server.written().pop().expect("a request");
    assert_eq!(request, format!("PATCH /users/{BO}"));
    assert_eq!(change, json!({"role": "admin"}));
    bench.click(&format!("role-{ADA}"));
    bench.click("choice-0");
    bench.wait_until("refusing", |bench| bench.shows("Hytte needs an admin."));
}

#[test]
fn an_admin_resets_a_password() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_admin();
    bench.click(&format!("reset-{BO}"));
    bench.wait_until("creating a link", |bench| {
        bench.shows("/reset-password#secret")
    });
    assert!(bench.shows("With this link Bo can choose"));
}

#[test]
fn an_admin_invites_with_a_link() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_admin();
    bench.click("invite");
    bench.write("mira@example.org");
    bench.click("dialog-submit");
    bench.wait_until("refusing", |bench| {
        bench.shows("This server sends no email.")
    });
    for _ in "mira@example.org".chars() {
        bench.press(Key::Backspace);
    }
    bench.click("dialog-submit");
    bench.wait_until("inviting", |bench| bench.shows("/invite#secret"));
}

#[test]
fn an_admin_lets_owners_invite() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_admin();
    bench.click("owners-invite");
    bench.wait_until("saving", |bench| !bench.server.written().is_empty());
    let (_, settings) = bench.server.written().pop().expect("a request");
    assert_eq!(settings, json!({"ownersInviteNewPeople": true}));
}

#[test]
fn an_admin_sets_up_google() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_admin();
    bench.click("google-client");
    assert!(bench.shows("/connect-google"));
    bench.click("dialog-0");
    bench.write("client");
    bench.click("dialog-1");
    bench.write("secret");
    bench.click("dialog-submit");
    bench.wait_until("saving", |bench| !bench.is_open("dialog"));
    let (_, client) = bench.server.written().pop().expect("a request");
    assert_eq!(
        client,
        json!({"clientId": "client", "clientSecret": "secret"})
    );
}

#[test]
fn an_admin_deletes_the_project_of_others() {
    let mut bench = Bench::new(SIZE, true);
    bench.open_admin();
    bench.click(&format!("open-shared-project-{GARDEN}"));
    bench.wait_until("loading the members", |bench| {
        bench.shows("mira@example.org")
    });
    bench.click("delete-project");
    bench.click("confirm");
    bench.wait_until("deleting", |bench| {
        bench.is_open(&format!("open-shared-project-{GARDEN}"))
    });
    let (request, _) = bench.server.written().pop().expect("a request");
    assert_eq!(request, format!("DELETE /projects/{GARDEN}"));
}

#[test]
fn the_admin_pages_are_accessible_and_fit() {
    for size in SIZES {
        let mut bench = Bench::new(size, true);
        bench.open_admin();
        bench.assert_accessible(size, "admin");
        for dialog in ["invite", "google-client"] {
            bench.click(dialog);
            bench.assert_accessible(size, dialog);
            bench.act(|s| s.dialog = None);
        }
        bench.click(&format!("open-shared-project-{GARDEN}"));
        bench.wait_until("loading", |bench| bench.shows("mira@example.org"));
        bench.assert_accessible(size, "shared project");
    }
}

#[test]
fn calendars_can_be_dragged_into_another_order() {
    let mut bench = Bench::new(SIZE, true);
    let calendars = [format!("calendar-{HOME}"), format!("calendar-{WORK}")];
    let is_first = |bench: &Bench, key: &str, other: &str| bench.top(key) < bench.top(other);
    let [home, work] = &calendars;
    assert!(is_first(&bench, home, work));
    bench.drag(&format!("move-{HOME}"), work);
    assert!(is_first(&bench, work, home));
    bench.wait_until("saving", |bench| !bench.server.written().is_empty());
    let (request, sidebar) = bench.server.written().pop().expect("a request");
    assert_eq!(request, "PUT /sidebar");
    assert_eq!(sidebar["calendarOrder"], json!([WORK, HOME]));
}

#[test]
fn a_calendar_cannot_be_dragged_into_another_project() {
    let mut bench = Bench::new(SIZE, true);
    bench.drag(&format!("move-{HOME}"), &format!("calendar-{CONCERTS}"));
    assert!(bench.rt.state.drop_target.is_none());
    assert_eq!(bench.server.written(), []);
}

#[test]
fn the_arrow_keys_move_a_project() {
    let mut bench = Bench::new(SIZE, true);
    let before = bench.top(&format!("fold-{CHOIR}"));
    let handle = format!("move-{CHOIR}");
    bench.rt.update(|_, tx| tx.focus(handle.as_str(), true));
    bench.settle();
    bench.press(Key::Up);
    assert!(bench.top(&format!("fold-{CHOIR}")) < before);
    bench.press(Key::Down);
    let is_back = |bench: &Bench| (bench.top(&format!("fold-{CHOIR}")) - before).abs() < 1.0;
    assert!(is_back(&bench));
    bench.wait_until("saving", |bench| bench.server.written().len() == 2);
    assert!(is_back(&bench));
}

#[test]
fn an_address_without_a_server_is_explained() {
    let mut bench = Bench::new(SIZE, false);
    bench.click("next");
    assert!(bench.shows("A server address looks like"));
    bench.assert_accessible(SIZE, "login");

    bench.click("server");
    bench.write("http://127.0.0.1:1");
    bench.press(Key::Enter);
    bench.wait_until("failing", |bench| bench.shows("can't reach the server"));
    assert!(bench.is_open("next"));
}

#[test]
fn login_sends_the_http_headers() {
    let mut bench = Bench::new(SIZE, false);
    bench.enter_server();
    for (index, name) in ["Authorization", "X-Token"].into_iter().enumerate() {
        bench.click("add-header");
        bench.click(&format!("header-name-{index}"));
        bench.write(name);
        bench.press(Key::Tab);
        bench.write("secret");
    }
    bench.assert_accessible(SIZE, "login");
    bench.click("next");
    assert!(bench.shows("Check the names and values"));

    bench.click("remove-header-0");
    bench.click("next");
    bench.wait_until("finding the server", |bench| bench.is_open("log-in"));
    bench.click("change-server");
    assert!(bench.is_open("header-name-0"));
    bench.click("next");
    bench.wait_until("finding the server", |bench| bench.is_open("log-in"));
    bench.write("ada@example.org");
    bench.click("password");
    bench.write("correct-horse");
    bench.click("log-in");
    bench.wait_until("logging in", |bench| bench.shows("Choir"));
    let requests = bench.server.requests();
    assert!(requests.len() > 3);
    for request in requests {
        assert!(request.contains("x-token: secret"), "{request}");
    }
}

#[test]
fn a_link_opens_its_event() {
    let mut bench = Bench::new(SIZE, true);
    let event = bench.rt.state.occurrences.iter();
    let concert = event.clone().find(|event| event.wording.title == CONCERT);
    let link = concert.expect("concert").id().link();
    bench.act(|s| s.go_to(Page::Settings));
    bench.follow(&link);
    assert!(bench.is_open("close-event"));
    assert!(bench.shows("Sound check at five"));
}

fn calendar_file(folder: &TempDir, name: &str, events: &[&str]) -> std::path::PathBuf {
    let events = events
        .iter()
        .map(|event| format!("BEGIN:VEVENT\r\n{event}\r\nDURATION:PT1H\r\nEND:VEVENT\r\n"));
    let events: String = events.collect();
    let file = folder.path().join(name);
    let content = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{events}END:VCALENDAR\r\n");
    std::fs::write(&file, content).expect("calendar file");
    file
}

const DENTIST: &str = "UID:dentist\r\nSUMMARY:Dentist fri 15:00\r\nDTSTART:20270112T083000";
const CHECKUP: &str = "UID:checkup\r\nSUMMARY:Checkup\r\nDTSTART:20270113T100000";
const HAIRCUT: &str = "UID:haircut\r\nSUMMARY:Haircut\r\nDTSTART:20270114T100000";

#[test]
fn dropped_events_are_added_one_by_one() {
    let mut bench = Bench::new(SIZE, true);
    let folder = tempfile::tempdir().expect("folder");
    let file = calendar_file(&folder, "events.ics", &[HAIRCUT, DENTIST, CHECKUP]);
    bench.drop_file(&file);
    assert!(bench.shows("Event 1 of 3"));
    bench.assert_accessible(SIZE, "import");
    bench.click("save");
    bench.wait_until("adding the first", |bench| bench.shows("Event 2 of 3"));
    let (request, event) = bench.server.written().pop().expect("a request");
    assert_eq!(request, "POST /events");
    assert_eq!(event["title"], "Dentist fri 15:00");
    let start = &event["schedule"]["span"]["start"]["local"];
    assert_eq!(start, "2027-01-12T08:30:00");

    bench.click("cancel");
    assert!(bench.shows("Event 3 of 3"));
    bench.click("save");
    bench.wait_until("adding the last", |bench| bench.rt.state.dialog.is_none());
    let (_, event) = bench.server.written().pop().expect("a request");
    assert_eq!(event["title"], "Haircut");
}

#[test]
fn escape_ends_an_import() {
    let mut bench = Bench::new(SIZE, true);
    let folder = tempfile::tempdir().expect("folder");
    let file = calendar_file(&folder, "events.ics", &[DENTIST, CHECKUP]);
    bench.drop_file(&file);
    assert!(bench.shows("Event 1 of 2"));
    bench.press(Key::Escape);
    assert!(bench.rt.state.dialog.is_none());
}

#[test]
fn files_from_the_command_line_wait_for_the_open_dialog() {
    let mut bench = Bench::new(SIZE, true);
    let folder = tempfile::tempdir().expect("folder");
    calendar_file(&folder, "one.ics", &[CHECKUP]);
    bench.write("n");
    bench.write("Coffee");
    let launch = LaunchArgs::new(vec!["one.ics".into()], Some(folder.path().to_owned()));
    bench.rt.update(|s, tx| import::launch(s, &launch, tx));
    bench.settle();
    assert!(bench.is_open("import"));
    bench.press(Key::Escape);
    bench.settle();
    assert!(bench.is_open("save") && !bench.is_open("import"));
}

#[test]
fn a_file_without_events_is_explained() {
    let mut bench = Bench::new(SIZE, true);
    let folder = tempfile::tempdir().expect("folder");
    bench.drop_file(&calendar_file(&folder, "empty.ics", &[]));
    assert!(bench.shows("There is no event in here that Hytte can read."));
}

#[test]
fn file_managers_pass_paths_or_links() {
    let folder = std::env::temp_dir();
    let [absolute, linked] = ["two.ics", "my three.ics"].map(|name| folder.join(name));
    let link = url::Url::from_file_path(&linked).expect("link");
    assert!(link.as_str().ends_with("my%20three.ics"));
    let args = [
        "one.ics".into(),
        absolute.clone().into(),
        link.as_str().into(),
        "hytte://event/1".into(),
    ];
    let files = import::files_in(&args, &folder);
    assert_eq!(files, [folder.join("one.ics"), absolute, linked]);
}
