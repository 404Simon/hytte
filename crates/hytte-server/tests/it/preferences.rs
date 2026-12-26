use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::Band;
use crate::calendars::no_preferences;
use crate::events::{Event, once, weekly};

impl Band {
    fn put(&self, token: &str, path: &str, body: &Value) -> StatusCode {
        self.send(Method::PUT, path, token, body).status()
    }

    fn changes_for(&self, token: &str) -> Value {
        let path = format!("{}/changes", self.path);
        self.send(Method::GET, &path, token, &Value::Null)
            .json()
            .unwrap()
    }
}

fn reminders_path(event: &Event) -> String {
    format!("{}/reminders", event.path)
}

#[test]
fn everyone_has_their_own_calendar_color_and_reminders() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let calendar = band.calendar(&band.path, "Gigs");
    let path = format!("{}/calendars/{calendar}/preferences", band.path);
    let mine = json!({
        "color": "#d50000",
        "reminders": { "timed": [10, 60], "allDay": [-540, 900] }
    });

    assert_eq!(band.put(&viewer, &path, &mine), StatusCode::NO_CONTENT);

    let seen = |token| band.changes_for(token)["calendars"][0].clone();
    assert_eq!(seen(&viewer)["preferences"], mine);
    assert_eq!(seen(&viewer)["color"], "#33b679");
    assert_eq!(seen(&band.owner)["preferences"], no_preferences());
    assert_eq!(
        band.put(&band.outsider(), &path, &mine),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn an_event_can_have_other_reminders_than_its_calendar() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let calendar = band.calendar(&band.path, "Gigs");
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));
    let path = reminders_path(&gig);
    let seen = |token| band.changes_for(token)["events"][0]["reminders"].clone();

    for reminders in [json!([5]), json!([])] {
        assert_eq!(band.put(&viewer, &path, &reminders), StatusCode::NO_CONTENT);
        assert_eq!(seen(&viewer), reminders);
        assert_eq!(seen(&band.owner), Value::Null);
    }

    let reset = band.send(Method::DELETE, &path, &viewer, &Value::Null);
    assert_eq!(reset.status(), StatusCode::NO_CONTENT);
    assert_eq!(seen(&viewer), Value::Null);
}

#[test]
fn both_parts_of_a_split_series_keep_reminders() {
    let band = Band::new();
    let calendar = band.calendar(&band.path, "Rehearsals");
    let rehearsal = band.event(&calendar, "Rehearsal", &weekly("2026-12-01"));
    band.put(&band.owner, &reminders_path(&rehearsal), &json!([5]));

    let (_, following) = band.change_following(&rehearsal, "2026-12-15", &json!({}));

    for event in [&rehearsal, &following] {
        assert_eq!(band.synced(event)["reminders"], json!([5]));
    }
}

#[test]
fn reminders_stay_within_limits() {
    let band = Band::new();
    let calendar = band.calendar(&band.path, "Gigs");
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));
    let eleven: Vec<i32> = (0..11).collect();

    for reminders in [json!([40_321]), json!([-1_441]), json!(eleven)] {
        assert_eq!(
            band.put(&band.owner, &reminders_path(&gig), &reminders),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{reminders}"
        );
    }
}
