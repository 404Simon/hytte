use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::band::Band;

pub const BERLIN: &str = "Europe/Berlin";

pub struct Event {
    pub id: String,
    pub path: String,
}

impl Event {
    pub fn new_id() -> Self {
        let id = Uuid::now_v7().to_string();
        Self {
            path: format!("/events/{id}"),
            id,
        }
    }
}

pub fn timed(day: &str, from: &str, to: &str) -> Value {
    let moment = |time| json!({ "local": format!("{day}T{time}:00"), "zone": BERLIN });
    json!({ "kind": "timed", "start": moment(from), "end": moment(to) })
}

pub fn once(day: &str) -> Value {
    json!({ "span": timed(day, "19:00", "21:00"), "repeat": null })
}

pub fn weekly(day: &str) -> Value {
    json!({
        "span": timed(day, "19:00", "21:00"),
        "repeat": { "rule": "FREQ=WEEKLY", "end": { "kind": "never" } }
    })
}

impl Band {
    pub fn create_event(&self, token: &str, body: &Value) -> StatusCode {
        self.send(Method::POST, "/events", token, body).status()
    }

    pub fn event(&self, calendar: &str, title: &str, schedule: &Value) -> Event {
        let event = Event::new_id();
        let body = json!({
            "id": event.id, "calendarId": calendar, "title": title, "schedule": schedule
        });
        assert_eq!(self.create_event(&self.owner, &body), StatusCode::CREATED);
        event
    }

    pub fn change(&self, token: &str, path: &str, changes: &Value) -> StatusCode {
        self.send(Method::PATCH, path, token, changes).status()
    }

    pub fn occurrences(&self, token: &str, from: &str, to: &str) -> Vec<Value> {
        self.query(token, from, to, BERLIN).json().unwrap()
    }

    fn query(&self, token: &str, from: &str, to: &str, zone: &str) -> Response {
        let path = format!("/occurrences?from={from}&to={to}&zone={zone}");
        self.send(Method::GET, &path, token, &Value::Null)
    }

    pub fn december(&self) -> Vec<Value> {
        self.occurrences(&self.owner, "2026-12-01", "2027-01-01")
    }
}

#[test]
fn owners_and_editors_manage_events() {
    let band = Band::new();
    let editor = band.member("editor");
    let calendar = band.calendar(&band.path, "Gigs");

    for token in [&band.owner, &editor] {
        let event = Event::new_id();
        let body = json!({
            "id": event.id,
            "calendarId": calendar,
            "title": "Gig",
            "description": "Bring the drums",
            "location": "Club",
            "schedule": once("2026-12-05")
        });
        assert_eq!(band.create_event(token, &body), StatusCode::CREATED);
        assert_eq!(band.create_event(token, &body), StatusCode::CONFLICT);
        assert_eq!(
            band.december(),
            [json!({
                "eventId": event.id,
                "calendarId": calendar,
                "date": null,
                "title": "Gig",
                "description": "Bring the drums",
                "location": "Club",
                "span": timed("2026-12-05", "19:00", "21:00")
            })]
        );

        let changes = json!({ "title": "Big gig", "schedule": once("2026-12-06") });
        assert_eq!(
            band.change(token, &event.path, &changes),
            StatusCode::NO_CONTENT
        );
        let occurrence = &band.december()[0];
        assert_eq!(occurrence["title"], "Big gig");
        assert_eq!(occurrence["description"], "Bring the drums");
        assert_eq!(occurrence["span"], timed("2026-12-06", "19:00", "21:00"));

        let removed = band.send(Method::DELETE, &event.path, token, &Value::Null);
        assert_eq!(removed.status(), StatusCode::NO_CONTENT);
        assert_eq!(band.december(), Vec::<Value>::new());
    }
}

#[test]
fn only_members_see_events_and_viewers_cannot_change_them() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let outsider = band.outsider();
    let calendar = band.calendar(&band.path, "Gigs");
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));
    let new = json!({
        "id": Event::new_id().id, "calendarId": calendar, "title": "Mine",
        "schedule": once("2026-12-05")
    });

    for (token, seen, refused) in [
        (&viewer, 1, StatusCode::FORBIDDEN),
        (&outsider, 0, StatusCode::NOT_FOUND),
        (&band.admin, 0, StatusCode::NOT_FOUND),
    ] {
        let occurrences = band.occurrences(token, "2026-12-01", "2027-01-01");
        assert_eq!(occurrences.len(), seen);
        assert_eq!(band.create_event(token, &new), refused);
        assert_eq!(
            band.change(token, &gig.path, &json!({ "title": "Mine" })),
            refused
        );
        let removed = band.send(Method::DELETE, &gig.path, token, &Value::Null);
        assert_eq!(removed.status(), refused);
    }
    assert_eq!(band.december()[0]["title"], "Gig");
}

#[test]
fn events_move_only_to_calendars_the_person_can_edit() {
    let band = Band::new();
    let editor = band.member("editor");
    let gigs = band.calendar(&band.path, "Gigs");
    let rehearsals = band.calendar(&band.path, "Rehearsals");
    let elsewhere = band.calendar(&band.project("Choir"), "Concerts");
    let gig = band.event(&gigs, "Gig", &once("2026-12-05"));
    let move_to = |calendar: &str| json!({ "calendarId": calendar });

    assert_eq!(
        band.change(&editor, &gig.path, &move_to(&rehearsals)),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        band.change(&editor, &gig.path, &move_to(&elsewhere)),
        StatusCode::NOT_FOUND
    );
    assert_eq!(band.december()[0]["calendarId"], *rehearsals);

    assert_eq!(
        band.change(&band.owner, &gig.path, &move_to(&elsewhere)),
        StatusCode::NO_CONTENT
    );
    assert_eq!(band.december()[0]["calendarId"], *elsewhere);
    assert_eq!(
        band.occurrences(&editor, "2026-12-01", "2027-01-01"),
        Vec::<Value>::new()
    );
}

#[test]
fn a_range_contains_the_days_of_the_viewers_time_zone() {
    let band = Band::new();
    let calendar = band.calendar(&band.path, "Gigs");
    band.event(&calendar, "Gig", &once("2026-12-05"));
    let seen = |from, to, zone| {
        let occurrences: Vec<Value> = band.query(&band.owner, from, to, zone).json().unwrap();
        occurrences.len()
    };

    assert_eq!(seen("2026-12-05", "2026-12-06", BERLIN), 1);
    assert_eq!(seen("2026-12-06", "2026-12-07", BERLIN), 0);
    assert_eq!(seen("2026-12-06", "2026-12-07", "Asia/Tokyo"), 1);
}

#[test]
fn invalid_requests_are_refused() {
    let band = Band::new();
    let calendar = band.calendar(&band.path, "Gigs");
    let backwards = json!({ "span": timed("2026-12-05", "21:00", "19:00"), "repeat": null });
    for (title, schedule) in [
        ("a".repeat(501), once("2026-12-05")),
        ("Gig".to_owned(), backwards),
    ] {
        let body = json!({
            "id": Event::new_id().id, "calendarId": calendar, "title": title,
            "schedule": schedule
        });
        assert_eq!(
            band.create_event(&band.owner, &body),
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    for (from, to, zone) in [
        ("2026-12-02", "2026-12-01", BERLIN),
        ("2026-01-01", "2028-01-01", BERLIN),
        ("2026-12-01", "2026-12-02", "Europe/Atlantis"),
    ] {
        let response = band.query(&band.owner, from, to, zone);
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
