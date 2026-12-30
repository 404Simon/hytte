use std::net::TcpListener;
use std::thread;

use reqwest::blocking::{Client, Response};
use reqwest::{Method, StatusCode, Url};
use serde_json::{Value, json};

use crate::band::{Band, eventually};

const NINA: &str = "nina@gmail.com";
const TEAM: &str = "team-nina@gmail.com";
const RETURN: &str = "https://hytte.example.org/connect-google";
const LESSON: &str = "0190b3f0e4b07cc3987ab8c5d6e7f801";
const LESSON_ID: &str = "0190b3f0-e4b0-7cc3-987a-b8c5d6e7f801";
const REST_ID: &str = "0190b3f0-e4b0-7cc3-987a-b8c5d6e7f802";

struct Google {
    url: String,
}

impl Google {
    fn open() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(|| {
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                axum::serve(listener, fake_google::router()).await.unwrap();
            });
        });
        Self { url }
    }

    fn control(&self, action: &str) {
        let done = Client::new()
            .post(format!("{}/{action}", self.url))
            .send()
            .unwrap();
        assert!(done.status().is_success());
    }

    fn call(&self, method: Method, path: &str, body: &Value) -> Response {
        Client::new()
            .request(method, format!("{}/calendar/calendars/{path}", self.url))
            .bearer_auth(format!("access:{NINA}"))
            .json(body)
            .send()
            .unwrap()
    }

    fn add(&self, calendar: &str, event: &Value) {
        let added = self.call(Method::POST, &format!("{calendar}/events"), event);
        assert_eq!(added.status(), StatusCode::OK);
    }

    fn patch(&self, id: &str, changes: &Value) {
        let answer = self.call(Method::PATCH, &format!("{NINA}/events/{id}"), changes);
        assert_eq!(answer.status(), StatusCode::OK);
    }

    fn event(&self, calendar: &str, id: &str) -> Value {
        self.call(
            Method::GET,
            &format!("{calendar}/events/{id}"),
            &Value::Null,
        )
        .json()
        .unwrap()
    }
}

fn lecture() -> Value {
    json!({
        "id": "lecture",
        "summary": "Statistics",
        "description": "Bring <b>paper</b><br>and pens &amp; ink, see <a href=\"https://example.org/?a=1&amp;b=2\">list</a>",
        "location": "Room 204",
        "start": { "dateTime": "2030-01-07T10:00:00", "timeZone": "Europe/Berlin" },
        "end": { "dateTime": "2030-01-07T12:00:00", "timeZone": "Europe/Berlin" },
        "recurrence": ["RRULE:FREQ=WEEKLY;UNTIL=20300204T090000Z"],
    })
}

fn meeting() -> Value {
    let mut event = lecture();
    let more = json!({
        "htmlLink": "https://calendar.google.com/event?eid=1",
        "transparency": "transparent",
        "attendees": [
            { "email": NINA, "self": true, "responseStatus": "accepted" },
            { "email": "mira@gmail.com", "displayName": "Mira", "responseStatus": "tentative",
              "optional": true, "additionalGuests": 2, "comment": "Maybe late" },
            { "email": "oskar@gmail.com", "responseStatus": "needsAction" },
            { "email": "room@google.com", "displayName": "Room 7", "resource": true },
        ],
        "conferenceData": { "entryPoints": [
            { "entryPointType": "video", "uri": "https://meet.google.com/abc", "label": "meet.google.com/abc" },
            { "entryPointType": "phone", "uri": "tel:+49-30-1", "label": "+49 30 1", "pin": "123" },
            { "entryPointType": "video", "uri": "javascript:alert(1)" },
        ] },
        "attachments": [
            { "fileUrl": "https://drive.google.com/1", "title": "Agenda" },
            { "fileUrl": "javascript:alert(1)", "title": "Trap" },
        ],
    });
    for (name, value) in more.as_object().unwrap() {
        event[name] = value.clone();
    }
    event
}

fn invited_meeting() -> Value {
    let mut event = meeting();
    event["organizer"] = json!({ "email": "team@group.google.com", "displayName": "Team" });
    event["creator"] = json!({ "email": "oskar@gmail.com" });
    event["guestsCanModify"] = true.into();
    event
}

fn lesson(calendar: &str) -> Value {
    json!({
        "id": LESSON_ID,
        "calendarId": calendar,
        "title": "Lesson",
        "schedule": {
            "span": {
                "kind": "timed",
                "start": { "local": "2030-03-04T17:00:00", "zone": "Europe/Berlin" },
                "end": { "local": "2030-03-04T18:00:00", "zone": "Europe/Berlin" },
            },
            "repeat": { "rule": "FREQ=WEEKLY", "end": { "kind": "never" } },
        },
    })
}

fn invitation() -> Value {
    json!({
        "id": "dinner",
        "summary": "Party",
        "start": { "dateTime": "2030-01-08T20:00:00", "timeZone": "Europe/Berlin" },
        "end": { "dateTime": "2030-01-08T23:00:00", "timeZone": "Europe/Berlin" },
        "organizer": { "email": "oskar@gmail.com" },
        "attendees": [
            { "email": "oskar@gmail.com", "responseStatus": "accepted" },
            { "email": "nina@googlemail.com", "self": true, "responseStatus": "needsAction" },
        ],
    })
}

impl Band {
    fn connected(google: &Google) -> Self {
        let band = Self::with_google(&google.url);
        band.configure_google();
        assert_eq!(band.connect(NINA), StatusCode::OK);
        band
    }

    fn configure_google(&self) {
        let client = json!({ "clientId": "hytte", "clientSecret": "very secret" });
        let saved = self.send(Method::PUT, "/admin/google", &self.admin, &client);
        assert_eq!(saved.status(), StatusCode::NO_CONTENT);
    }

    fn login_url(&self) -> Url {
        let body = json!({ "redirectUri": RETURN });
        let login: Value = self
            .send(Method::POST, "/google/login", &self.owner, &body)
            .json()
            .unwrap();
        login["url"].as_str().unwrap().parse().unwrap()
    }

    fn connect(&self, email: &str) -> StatusCode {
        let url = self.login_url();
        let (_, state) = url.query_pairs().find(|(name, _)| name == "state").unwrap();
        self.finish_login(&self.owner, &state, email)
    }

    fn finish_login(&self, token: &str, state: &str, code: &str) -> StatusCode {
        let body = json!({ "state": state, "code": code });
        self.send(Method::POST, "/google/accounts", token, &body)
            .status()
    }

    fn account(&self) -> String {
        let google: Value = self.get("/google", &self.owner);
        let id = google["accounts"][0]["id"].as_str().unwrap();
        format!("/google/accounts/{id}")
    }

    fn add_google(&self, calendar: &str) -> String {
        let path = format!("{}/calendars", self.account());
        let body = json!({ "calendarId": calendar });
        let added = self.send(Method::POST, &path, &self.owner, &body);
        assert_eq!(added.status(), StatusCode::OK);
        let added: Value = added.json().unwrap();
        format!("/subscriptions/{}", added["id"].as_str().unwrap())
    }

    fn calendar_of(&self, project: &str) -> String {
        self.copy_of(project, &self.owner)["calendars"][0]["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    fn calendar_named(&self, project: &str, name: &str) -> String {
        self.copy_of(project, &self.owner)["calendars"]
            .as_array()
            .unwrap()
            .iter()
            .find(|calendar| calendar["name"] == name)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    fn shown(&self, project: &str, title: &str) -> Value {
        self.copy_of(project, &self.owner)["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| event["title"] == title)
            .unwrap_or_else(|| panic!("there is no {title}"))
            .clone()
    }

    fn event_path(&self, project: &str, title: &str) -> String {
        format!(
            "/events/{}",
            self.shown(project, title)["id"].as_str().unwrap()
        )
    }

    fn do_it(&self, method: Method, path: &str, token: &str, body: &Value) {
        let done = self.send(method, path, token, body);
        assert!(done.status().is_success(), "{path}: {}", done.status());
    }

    fn create_lesson(&self, calendar: &str) {
        self.do_it(Method::POST, "/events", &self.owner, &lesson(calendar));
    }
}

#[test]
fn an_account_connects_only_through_its_own_login() {
    let google = Google::open();
    let band = Band::with_google(&google.url);
    let body = json!({ "redirectUri": RETURN });
    let login = band.send(Method::POST, "/google/login", &band.owner, &body);
    assert_eq!(login.status(), StatusCode::NOT_IMPLEMENTED);
    let client = json!({ "clientId": "mine", "clientSecret": "mine" });
    let refused = band.send(Method::PUT, "/admin/google", &band.owner, &client);
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);

    band.configure_google();
    let shown: Value = band.get("/admin/google", &band.admin);
    assert_eq!(shown, json!({ "clientId": "hytte" }));
    let url = band.login_url();
    let query: std::collections::HashMap<_, _> = url.query_pairs().collect();
    assert_eq!(query["client_id"], "hytte");
    assert_eq!(query["redirect_uri"], RETURN);
    assert_eq!(query["access_type"], "offline");
    let state = &query["state"];
    assert_eq!(
        band.finish_login(&band.admin, state, NINA),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        band.finish_login(&band.owner, "made up", NINA),
        StatusCode::NOT_FOUND
    );
    assert_eq!(band.finish_login(&band.owner, state, NINA), StatusCode::OK);
    assert_eq!(
        band.finish_login(&band.owner, state, NINA),
        StatusCode::NOT_FOUND
    );
    let body = json!({ "redirectUri": RETURN, "fromApp": true });
    let login = band.send(Method::POST, "/google/login", &band.owner, &body);
    let login: Value = login.json().unwrap();
    let url: Url = login["url"].as_str().unwrap().parse().unwrap();
    let (_, state) = url.query_pairs().find(|(name, _)| name == "state").unwrap();
    assert!(state.starts_with("app."));
    assert_eq!(band.finish_login(&band.owner, &state, NINA), StatusCode::OK);
    assert_eq!(band.connect("careless@gmail.com"), StatusCode::FORBIDDEN);

    let accounts: Value = band.get("/google", &band.owner);
    assert_eq!(accounts["accounts"].as_array().unwrap().len(), 1);
    assert_eq!(accounts["accounts"][0]["email"], NINA);
    let others: Value = band.get("/google", &band.admin);
    assert_eq!(others["accounts"], json!([]));
    let stranger = band.send(
        Method::GET,
        &format!("{}/calendars", band.account()),
        &band.admin,
        &Value::Null,
    );
    assert_eq!(stranger.status(), StatusCode::NOT_FOUND);
    for file in std::fs::read_dir(band.data_dir()).unwrap() {
        let content = std::fs::read(file.unwrap().path()).unwrap();
        let content = String::from_utf8_lossy(&content);
        assert!(!content.contains("very secret") && !content.contains("refresh:"));
    }
}

#[test]
fn a_calendar_shows_its_events_with_changed_dates() {
    let google = Google::open();
    google.add(NINA, &lecture());
    google.patch(
        "lecture_20300114T090000Z",
        &json!({
            "summary": "Exam",
            "start": { "dateTime": "2030-01-15T14:00:00+01:00" },
            "end": { "dateTime": "2030-01-15T16:00:00+01:00" },
        }),
    );
    google.patch(
        "lecture_20300121T090000Z",
        &json!({ "status": "cancelled" }),
    );
    google.add(
        NINA,
        &json!({
            "id": "trip", "summary": "Trip",
            "start": { "date": "2030-01-10" }, "end": { "date": "2030-01-12" },
        }),
    );
    let band = Band::connected(&google);
    band.add_google(NINA);

    let personal = band.personal(&band.owner);
    let calendar = &band.copy_of(&personal, &band.owner)["calendars"][0];
    assert_eq!(calendar["name"], "Private");
    assert_eq!(calendar["color"], "#9fe1e7");
    assert_eq!(calendar["subscription"]["access"], "edit");
    assert_eq!(calendar["preferences"]["reminders"]["timed"], json!([45]));
    assert_eq!(
        band.shown(&personal, "Statistics")["description"],
        "Bring paper\nand pens & ink, see list (https://example.org/?a=1&b=2)"
    );
    let occurrences: Vec<Value> = band.get(
        "/occurrences?from=2030-01-01&to=2030-03-01&zone=Europe/Berlin",
        &band.owner,
    );
    let mut shown: Vec<_> = occurrences
        .iter()
        .map(|occurrence| {
            let start = &occurrence["span"]["start"];
            let start = start["local"].as_str().or(start.as_str()).unwrap();
            (start, occurrence["title"].as_str().unwrap())
        })
        .collect();
    shown.sort_unstable();
    assert_eq!(
        shown,
        [
            ("2030-01-07T10:00:00", "Statistics"),
            ("2030-01-10", "Trip"),
            ("2030-01-15T14:00:00", "Exam"),
            ("2030-01-28T10:00:00", "Statistics"),
            ("2030-02-04T10:00:00", "Statistics"),
        ]
    );
}

#[test]
fn changes_in_google_arrive() {
    let google = Google::open();
    google.add(NINA, &lecture());
    google.add(
        NINA,
        &json!({
            "id": "trip", "summary": "Trip",
            "start": { "date": "2030-01-10" }, "end": { "date": "2030-01-12" },
        }),
    );
    let mut band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let id = band.shown(&personal, "Statistics")["id"].clone();

    google.patch("lecture", &json!({ "summary": "Algebra" }));
    google.call(Method::DELETE, &format!("{NINA}/events/trip"), &Value::Null);
    band.restart();
    eventually(|| band.titles(&personal, &band.owner) == ["Algebra"]);
    assert_eq!(band.shown(&personal, "Algebra")["id"], id);

    google.patch("lecture", &json!({ "summary": "Analysis" }));
    google.control(&format!("forget-changes/{NINA}"));
    band.restart();
    eventually(|| band.titles(&personal, &band.owner) == ["Analysis"]);
    assert_eq!(band.shown(&personal, "Analysis")["id"], id);
}

#[test]
fn edits_reach_google_without_touching_other_fields() {
    let google = Google::open();
    google.add(NINA, &lecture());
    let band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let path = band.event_path(&personal, "Statistics");
    let owner = &band.owner;

    band.do_it(Method::PATCH, &path, owner, &json!({ "title": "Algebra" }));
    eventually(|| google.event(NINA, "lecture")["summary"] == "Algebra");
    let event = google.event(NINA, "lecture");
    assert_eq!(event["description"], lecture()["description"]);
    assert_eq!(event["recurrence"], lecture()["recurrence"]);

    let occurrence = format!("{path}/occurrences/2030-01-14");
    let changes = json!({ "location": "Great hall" });
    band.do_it(Method::PATCH, &occurrence, owner, &changes);
    let instance = "lecture_20300114T090000Z";
    eventually(|| google.event(NINA, instance)["location"] == "Great hall");
    band.do_it(Method::DELETE, &occurrence, owner, &Value::Null);
    eventually(|| google.event(NINA, instance)["status"] == "cancelled");
    band.do_it(
        Method::POST,
        &format!("{occurrence}/restore"),
        owner,
        &Value::Null,
    );
    eventually(|| google.event(NINA, instance)["status"] == "confirmed");
    assert_eq!(google.event(NINA, instance)["location"], "Great hall");
    assert_eq!(google.event(NINA, "lecture")["location"], "Room 204");

    band.do_it(Method::DELETE, &path, owner, &Value::Null);
    eventually(|| google.event(NINA, "lecture")["status"] == "cancelled");
    band.do_it(
        Method::POST,
        &format!("{path}/restore"),
        owner,
        &Value::Null,
    );
    eventually(|| google.event(NINA, "lecture")["status"] == "confirmed");
    assert_eq!(band.titles(&personal, owner), ["Algebra"]);
}

#[test]
fn a_new_series_can_be_split_and_moved() {
    let google = Google::open();
    let band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let calendar = band.calendar_of(&personal);
    band.create_lesson(&calendar);
    eventually(|| google.event(NINA, LESSON)["summary"] == "Lesson");
    let event = google.event(NINA, LESSON);
    assert_eq!(event["recurrence"], json!(["RRULE:FREQ=WEEKLY"]));
    assert_eq!(event["start"]["dateTime"], "2030-03-04T16:00:00Z");
    assert_eq!(event["start"]["timeZone"], "Europe/Berlin");

    let following = json!({ "newId": REST_ID, "changes": { "title": "Concert" } });
    let path = format!("/events/{LESSON_ID}");
    band.do_it(
        Method::PATCH,
        &format!("{path}/following/2030-04-08"),
        &band.owner,
        &following,
    );
    let rest = REST_ID.replace('-', "");
    eventually(|| google.event(NINA, &rest)["summary"] == "Concert");
    eventually(|| {
        google.event(NINA, LESSON)["recurrence"]
            == json!(["RRULE:FREQ=WEEKLY;UNTIL=20300407T150000Z"])
    });

    let own = band.calendar(&band.path, "Rehearsals");
    band.do_it(
        Method::PATCH,
        &path,
        &band.owner,
        &json!({ "calendarId": own }),
    );
    eventually(|| google.event(NINA, LESSON)["status"] == "cancelled");
    assert_eq!(band.titles(&band.path, &band.owner), ["Lesson"]);
    assert_eq!(band.titles(&personal, &band.owner), ["Concert"]);
    band.do_it(
        Method::PATCH,
        &path,
        &band.owner,
        &json!({ "calendarId": calendar }),
    );
    eventually(|| google.event(NINA, LESSON)["status"] == "confirmed");
    assert_eq!(band.titles(&personal, &band.owner), ["Concert", "Lesson"]);
}

#[test]
fn an_event_keeps_everything_when_it_moves_within_google() {
    let google = Google::open();
    google.add(NINA, &meeting());
    google.patch("lecture_20300114T090000Z", &json!({ "summary": "Exam" }));
    let mut band = Band::connected(&google);
    band.add_google(NINA);
    band.add_google(TEAM);
    let personal = band.personal(&band.owner);
    let owner = &band.owner;
    let path = band.event_path(&personal, "Statistics");
    let move_to = |calendar: &str| {
        let body = json!({ "calendarId": calendar, "title": "Algebra" });
        band.send(Method::PATCH, &path, owner, &body).status()
    };

    let own = band.calendar(&band.path, "Rehearsals");
    assert_eq!(move_to(&own), StatusCode::CONFLICT);
    assert_eq!(
        move_to(&band.calendar_named(&personal, "Team")),
        StatusCode::NO_CONTENT
    );
    eventually(|| google.event(TEAM, "lecture")["summary"] == "Algebra");
    let moved = google.event(TEAM, "lecture");
    for kept in ["attendees", "conferenceData", "attachments"] {
        assert_eq!(moved[kept], meeting()[kept]);
    }
    assert_eq!(
        google.event(TEAM, "lecture_20300114T090000Z")["summary"],
        "Exam"
    );
    assert_eq!(google.event(NINA, "lecture")["status"], "cancelled");
    band.restart();
    eventually(|| band.subscriptions(&band.owner)[0]["failed"] == false);
    assert_eq!(band.titles(&personal, &band.owner), ["Algebra"]);
}

#[test]
fn a_refused_move_puts_the_event_back() {
    let google = Google::open();
    google.add(NINA, &meeting());
    let band = Band::connected(&google);
    band.add_google(NINA);
    band.add_google(TEAM);
    let personal = band.personal(&band.owner);
    let calendar = |name: &str| band.calendar_named(&personal, name);
    google.control(&format!("lock/{TEAM}"));
    band.do_it(
        Method::PATCH,
        &band.event_path(&personal, "Statistics"),
        &band.owner,
        &json!({ "calendarId": calendar("Team") }),
    );
    eventually(|| {
        band.titles(&personal, &band.owner) == ["Statistics"]
            && band.shown(&personal, "Statistics")["calendarId"] == calendar("Private")
    });
    assert_eq!(google.event(NINA, "lecture")["status"], "confirmed");
}

#[test]
fn both_parts_of_a_split_series_keep_their_guests() {
    let google = Google::open();
    google.add(NINA, &meeting());
    let band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let path = band.event_path(&personal, "Statistics");
    band.do_it(
        Method::PATCH,
        &format!("{path}/following/2030-01-21"),
        &band.owner,
        &json!({ "newId": REST_ID, "changes": { "title": "Algebra" } }),
    );
    let rest = REST_ID.replace('-', "");
    eventually(|| !google.event(NINA, &rest)["attendees"].is_null());
    let event = google.event(NINA, &rest);
    let guests = event["attendees"].as_array().unwrap();
    let emails: Vec<_> = guests.iter().map(|guest| &guest["email"]).collect();
    assert_eq!(emails, ["mira@gmail.com", "oskar@gmail.com"]);
    assert!(event["hangoutLink"].is_string());
    assert_eq!(event["attachments"][0], meeting()["attachments"][0]);
    assert_eq!(event["transparency"], "transparent");
}

#[test]
fn guests_and_a_video_call_are_added_and_removed() {
    let google = Google::open();
    google.add(NINA, &lecture());
    let band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let path = band.event_path(&personal, "Statistics");
    let change = |extras: Value| {
        let body = json!({ "extras": extras });
        band.do_it(Method::PATCH, &path, &band.owner, &body);
    };
    let guests = || {
        let event = google.event(NINA, "lecture");
        let attendees = event["attendees"].as_array().cloned().unwrap_or_default();
        attendees
            .into_iter()
            .map(|guest| (guest["email"].clone(), guest["responseStatus"].clone()))
            .collect::<Vec<_>>()
    };

    change(json!({ "guests": ["Mira@gmail.com", "mira@gmail.com"], "videoCall": true }));
    eventually(|| google.event(NINA, "lecture")["hangoutLink"].is_string());
    assert_eq!(guests(), [("mira@gmail.com".into(), Value::Null)]);
    eventually(|| band.shown(&personal, "Statistics")["extras"][0]["calls"][0]["kind"] == "video");

    let mira = json!({ "email": "mira@gmail.com", "responseStatus": "accepted" });
    google.patch("lecture", &json!({ "attendees": [mira] }));
    change(json!({ "guests": ["mira@gmail.com", "oskar@gmail.com"] }));
    eventually(|| guests().len() == 2);
    assert_eq!(guests()[0], ("mira@gmail.com".into(), "accepted".into()));

    change(json!({ "guests": ["oskar@gmail.com"], "videoCall": false }));
    eventually(|| guests() == [("oskar@gmail.com".into(), Value::Null)]);
    assert!(google.event(NINA, "lecture")["conferenceData"].is_null());
}

#[test]
fn a_series_with_a_distant_end_arrives_without_an_end() {
    let google = Google::open();
    let band = Band::connected(&google);
    band.add_google(NINA);
    let calendar = band.calendar_of(&band.personal(&band.owner));
    let mut body = lesson(&calendar);
    body["schedule"]["repeat"]["end"] = json!({ "kind": "until", "date": "9999-12-31" });

    band.do_it(Method::POST, "/events", &band.owner, &body);

    let recurrence = || google.event(NINA, LESSON)["recurrence"].clone();
    eventually(|| !recurrence().is_null());
    assert!(!recurrence()[0].as_str().unwrap().contains("UNTIL"));
}

#[test]
fn a_new_event_invites_its_guests() {
    let google = Google::open();
    let band = Band::connected(&google);
    band.add_google(NINA);
    let create = |calendar: &str, id: &str| {
        let mut body = lesson(calendar);
        body["id"] = id.into();
        body["extras"] = json!({ "guests": ["mira@gmail.com"], "videoCall": true });
        band.send(Method::POST, "/events", &band.owner, &body)
            .status()
    };
    let personal = band.calendar_of(&band.personal(&band.owner));
    assert_eq!(create(&personal, LESSON_ID), StatusCode::CREATED);
    eventually(|| google.event(NINA, LESSON)["hangoutLink"].is_string());
    let event = google.event(NINA, LESSON);
    assert_eq!(event["attendees"][0]["email"], "mira@gmail.com");
    let own = band.calendar(&band.path, "Rehearsals");
    assert_eq!(create(&own, REST_ID), StatusCode::FORBIDDEN);
}

#[test]
fn a_shared_link_decides_what_members_can_do() {
    let google = Google::open();
    google.add(NINA, &lecture());
    google.add(
        NINA,
        &json!({
            "id": "doctor", "summary": "Doctor", "visibility": "private",
            "start": { "date": "2030-01-10" }, "end": { "date": "2030-01-11" },
        }),
    );
    google.add(NINA, &invitation());
    let band = Band::connected(&google);
    let editor = band.member("editor");
    let subscription = band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let edit = |title: &str| {
        let path = band.event_path(&band.path, title);
        band.send(Method::PATCH, &path, &editor, &json!({ "title": "Mine" }))
            .status()
    };

    for (access, titles) in [
        ("busy", vec!["", "", ""]),
        ("details", vec!["Doctor", "Party", "Statistics"]),
        ("edit", vec!["Doctor", "Party", "Statistics"]),
    ] {
        assert_eq!(
            band.link(&band.owner, &subscription, access),
            StatusCode::NO_CONTENT
        );
        assert_eq!(band.titles(&band.path, &editor), titles, "{access}");
        for title in titles.iter().filter(|_| access != "edit") {
            assert_eq!(edit(title), StatusCode::FORBIDDEN, "{access} {title}");
        }
    }
    assert_eq!(edit("Party"), StatusCode::FORBIDDEN);
    assert_eq!(edit("Statistics"), StatusCode::NO_CONTENT);
    eventually(|| google.event(NINA, "lecture")["summary"] == "Mine");
    eventually(|| band.titles(&personal, &band.owner) == ["Doctor", "Mine", "Party"]);
    assert_eq!(google.event(NINA, "doctor")["summary"], "Doctor");
}

#[test]
fn an_invitation_is_answered_from_the_inbox() {
    let google = Google::open();
    google.add(NINA, &invitation());
    let mut band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let inbox: Value = band.get("/inbox", &band.owner);
    assert_eq!(inbox["eventInvites"][0]["title"], "Party");

    let path = band.event_path(&personal, "Party");
    let answer = json!({ "answer": "yes" });
    band.do_it(Method::PUT, &format!("{path}/answer"), &band.owner, &answer);
    let attendees = || google.event(NINA, "dinner")["attendees"].clone();
    eventually(|| attendees()[1]["responseStatus"] == "accepted");
    assert_eq!(attendees()[0]["email"], "oskar@gmail.com");
    let inbox: Value = band.get("/inbox", &band.owner);
    assert_eq!(inbox["eventInvites"], json!([]));
    let refused = band.send(
        Method::PATCH,
        &path,
        &band.owner,
        &json!({ "title": "My party" }),
    );
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);

    let mut changed = attendees();
    changed[1]["responseStatus"] = "declined".into();
    google.patch("dinner", &json!({ "attendees": changed }));
    band.restart();
    eventually(|| band.shown(&personal, "Party")["answers"][0]["answer"] == "no");
}

#[test]
fn members_see_everything_unless_only_busy_times_are_shared() {
    let google = Google::open();
    let mut event = invited_meeting();
    event["visibility"] = "private".into();
    event["transparency"] = "opaque".into();
    google.add(NINA, &event);
    let band = Band::connected(&google);
    let viewer = band.member("viewer");
    let subscription = band.add_google(NINA);
    let everything = band.shown(&band.personal(&band.owner), "Statistics")["extras"].clone();
    assert_eq!(everything[0]["guests"][0]["email"], "mira@gmail.com");

    for (access, title, extras) in [
        ("details", "Statistics", &everything),
        ("busy", "", &json!([])),
        ("edit", "Statistics", &everything),
    ] {
        band.link(&band.owner, &subscription, access);
        let event = band.copy_of(&band.path, &viewer)["events"][0].clone();
        assert_eq!(event["title"], title, "{access}");
        assert_eq!(&event["extras"], extras, "{access}");
    }
}

#[test]
fn editors_invite_guests_through_a_shared_link() {
    let google = Google::open();
    google.add(NINA, &lecture());
    let band = Band::connected(&google);
    let editor = band.member("editor");
    let subscription = band.add_google(NINA);
    let body = json!({ "extras": { "guests": ["mira@gmail.com"] } });
    let invite = || {
        let path = band.event_path(&band.path, "Statistics");
        band.send(Method::PATCH, &path, &editor, &body).status()
    };

    band.link(&band.owner, &subscription, "details");
    assert_eq!(invite(), StatusCode::FORBIDDEN);
    band.link(&band.owner, &subscription, "edit");
    assert_eq!(invite(), StatusCode::NO_CONTENT);
    eventually(|| google.event(NINA, "lecture")["attendees"][0]["email"] == "mira@gmail.com");
}

#[test]
fn a_shared_invitation_is_asked_once_and_only_of_its_owner() {
    let google = Google::open();
    google.add(NINA, &invitation());
    let band = Band::connected(&google);
    let editor = band.member("editor");
    let subscription = band.add_google(NINA);
    band.link(&band.owner, &subscription, "edit");
    let invites = |token: &str| {
        let inbox: Value = band.get("/inbox", token);
        inbox["eventInvites"].as_array().unwrap().len()
    };
    assert_eq!((invites(&band.owner), invites(&editor)), (1, 0));

    let path = format!("{}/answer", band.event_path(&band.path, "Party"));
    let answer = json!({ "answer": "yes" });
    let refused = band.send(Method::PUT, &path, &editor, &answer);
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
    band.do_it(Method::PUT, &path, &band.owner, &answer);
    eventually(|| google.event(NINA, "dinner")["attendees"][1]["responseStatus"] == "accepted");
    eventually(|| invites(&band.owner) == 0);
}

#[test]
fn everything_google_knows_is_shown_to_the_owner() {
    let google = Google::open();
    let meeting = invited_meeting();
    google.add(NINA, &meeting);
    let mut attendees = meeting["attendees"].clone();
    attendees[1]["responseStatus"] = "declined".into();
    google.patch(
        "lecture_20300114T090000Z",
        &json!({ "attendees": attendees }),
    );
    let mut band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let extras = band.shown(&personal, "Statistics")["extras"].clone();
    assert_eq!(
        extras[0],
        json!({
            "date": null,
            "url": "https://calendar.google.com/event?eid=1",
            "organizer": "Team",
            "creator": "oskar@gmail.com",
            "guests": [
                { "email": "mira@gmail.com", "name": "Mira", "answer": "maybe",
                  "optional": true, "companions": 2, "comment": "Maybe late" },
                { "email": "oskar@gmail.com", "name": null, "answer": null,
                  "optional": false, "companions": 0, "comment": "" },
            ],
            "rooms": ["Room 7"],
            "calls": [
                { "kind": "video", "url": "https://meet.google.com/abc",
                  "label": "meet.google.com/abc", "code": null },
                { "kind": "phone", "url": "tel:+49-30-1", "label": "+49 30 1", "code": "123" },
            ],
            "attachments": [{ "url": "https://drive.google.com/1", "title": "Agenda" }],
            "private": false,
            "free": true,
            "callRequested": false,
        })
    );
    assert_eq!(extras[1]["date"], "2030-01-14");
    assert_eq!(extras[1]["guests"][0]["answer"], "no");

    attendees[1]["responseStatus"] = "accepted".into();
    google.patch("lecture", &json!({ "attendees": attendees }));
    band.restart();
    eventually(|| band.shown(&personal, "Statistics")["extras"][0]["guests"][0]["answer"] == "yes");
}

#[test]
fn edits_wait_while_google_is_away() {
    let google = Google::open();
    google.add(NINA, &lecture());
    let mut band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let failed = |band: &Band| band.subscriptions(&band.owner)[0]["failed"] == true;

    google.control("break");
    let path = band.event_path(&personal, "Statistics");
    band.do_it(
        Method::PATCH,
        &path,
        &band.owner,
        &json!({ "title": "Algebra" }),
    );
    eventually(|| failed(&band));
    google.control("repair");
    google.patch("lecture", &json!({ "location": "Room 7" }));
    band.restart();
    eventually(|| google.event(NINA, "lecture")["summary"] == "Algebra");
    eventually(|| band.shown(&personal, "Algebra")["location"] == "Room 7");
    assert_eq!(google.event(NINA, "lecture")["location"], "Room 7");
    assert!(!failed(&band));
}

#[test]
fn a_refused_edit_is_taken_back() {
    let google = Google::open();
    google.add(NINA, &lecture());
    let band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let calendar = band.calendar_of(&personal);

    google.control(&format!("lock/{NINA}"));
    let path = band.event_path(&personal, "Statistics");
    band.do_it(
        Method::PATCH,
        &path,
        &band.owner,
        &json!({ "title": "Algebra" }),
    );
    let access = || {
        let copy = band.copy_of(&personal, &band.owner);
        copy["calendars"][0]["subscription"]["access"].clone()
    };
    eventually(|| access() == "details");
    assert_eq!(band.titles(&personal, &band.owner), ["Statistics"]);
    let lesson = json!({
        "id": LESSON_ID, "calendarId": calendar, "title": "Lesson",
        "schedule": {
            "span": { "kind": "allDay", "start": "2030-03-04", "end": "2030-03-05" },
        },
    });
    let refused = band.send(Method::POST, "/events", &band.owner, &lesson);
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
}

#[test]
fn a_refused_removal_does_not_stop_the_calendar() {
    let google = Google::open();
    google.add(NINA, &lecture());
    let band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let own = band.calendar(&band.path, "Rehearsals");

    google.control(&format!("lock/{NINA}"));
    google.call(
        Method::POST,
        &format!("{NINA}/events"),
        &json!({
            "id": "trip", "summary": "Trip",
            "start": { "date": "2030-01-10" }, "end": { "date": "2030-01-12" },
        }),
    );
    let path = band.event_path(&personal, "Statistics");
    band.do_it(
        Method::PATCH,
        &path,
        &band.owner,
        &json!({ "calendarId": own }),
    );
    eventually(|| band.titles(&personal, &band.owner) == ["Statistics", "Trip"]);
    assert_eq!(band.titles(&band.path, &band.owner), ["Statistics"]);
}

#[test]
fn an_expired_login_can_be_renewed_and_ended() {
    let google = Google::open();
    google.add(NINA, &lecture());
    let mut band = Band::connected(&google);
    band.add_google(NINA);
    let personal = band.personal(&band.owner);
    let expired = |band: &Band| {
        let google: Value = band.get("/google", &band.owner);
        google["accounts"][0]["expired"] == true
    };
    let revoke = || {
        Client::new()
            .post(format!("{}/revoke", google.url))
            .form(&[("token", format!("refresh:{NINA}"))])
            .send()
            .unwrap()
    };
    assert!(revoke().status().is_success());
    band.restart();
    eventually(|| expired(&band));
    assert_eq!(band.titles(&personal, &band.owner), ["Statistics"]);

    google.control(&format!("renew/{NINA}"));
    assert_eq!(band.connect(NINA), StatusCode::OK);
    assert!(!expired(&band));

    let account = band.account();
    let stranger = band.send(Method::DELETE, &account, &band.admin, &Value::Null);
    assert_eq!(stranger.status(), StatusCode::NOT_FOUND);
    band.do_it(Method::DELETE, &account, &band.owner, &Value::Null);
    assert_eq!(band.titles(&personal, &band.owner), Vec::<String>::new());
    assert_eq!(band.subscriptions(&band.owner), Vec::<Value>::new());
    assert_eq!(google.event(NINA, "lecture")["status"], "confirmed");
    assert_eq!(band.connect(NINA), StatusCode::FORBIDDEN);
}
