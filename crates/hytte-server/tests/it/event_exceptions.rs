use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::Band;
use crate::events::{Event, once, timed, weekly};

impl Band {
    fn rehearsal(&self) -> Event {
        let calendar = self.calendar(&self.path, "Rehearsals");
        self.event(&calendar, "Rehearsal", &weekly("2026-12-01"))
    }

    fn call(&self, method: Method, path: &str) -> StatusCode {
        self.send(method, path, &self.owner, &Value::Null).status()
    }

    pub fn change_following(
        &self,
        event: &Event,
        date: &str,
        changes: &Value,
    ) -> (StatusCode, Event) {
        let new = Event::new_id();
        let path = format!("{}/following/{date}", event.path);
        let body = json!({ "newId": new.id, "changes": changes });
        let status = self.change(&self.owner, &path, &body);
        (status, new)
    }

    fn remove_following(&self, event: &Event, date: &str) -> (StatusCode, Event) {
        let new = Event::new_id();
        let path = format!("{}/following/{date}?newId={}", event.path, new.id);
        (self.call(Method::DELETE, &path), new)
    }

    fn december_of(&self, event: &Event) -> Vec<(String, String)> {
        self.december()
            .iter()
            .filter(|occurrence| occurrence["eventId"] == *event.id)
            .map(|occurrence| {
                let text = |key: &str| occurrence[key].as_str().unwrap().to_owned();
                (text("date"), text("title"))
            })
            .collect()
    }
}

fn on(event: &Event, date: &str) -> String {
    format!("{}/occurrences/{date}", event.path)
}

fn titled<const N: usize>(occurrences: [(&str, &str); N]) -> Vec<(String, String)> {
    occurrences
        .map(|(date, title)| (date.to_owned(), title.to_owned()))
        .to_vec()
}

#[test]
fn one_occurrence_changes_without_the_others() {
    let band = Band::new();
    let rehearsal = band.rehearsal();
    let eighth = on(&rehearsal, "2026-12-08");
    let late = timed("2026-12-09", "20:00", "22:00");

    for changes in [json!({ "title": "Recording" }), json!({ "span": late })] {
        assert_eq!(
            band.change(&band.owner, &eighth, &changes),
            StatusCode::NO_CONTENT
        );
    }
    let changes = json!({ "title": "Practice", "location": "Cellar" });
    band.change(&band.owner, &rehearsal.path, &changes);

    let december = band.december();
    let second = december
        .iter()
        .find(|occurrence| occurrence["date"] == "2026-12-08")
        .unwrap();
    assert_eq!(second["title"], "Recording");
    assert_eq!(second["location"], "Cellar");
    assert_eq!(second["start"], "2026-12-09T20:00:00");
    assert_eq!(second["end"], "2026-12-09T22:00:00");
    let others = december
        .iter()
        .filter(|occurrence| occurrence["title"] == "Practice");
    assert_eq!(others.count(), 4);
}

#[test]
fn one_occurrence_is_cancelled_and_restored_with_its_changes() {
    let band = Band::new();
    let rehearsal = band.rehearsal();
    let eighth = on(&rehearsal, "2026-12-08");
    let restore = format!("{eighth}/restore");
    let recording = json!({ "title": "Recording" });
    band.change(&band.owner, &eighth, &recording);
    let before = band.december();

    assert_eq!(band.call(Method::POST, &restore), StatusCode::NOT_FOUND);
    assert_eq!(band.call(Method::DELETE, &eighth), StatusCode::NO_CONTENT);
    assert_eq!(band.december().len(), 4);
    assert_eq!(band.call(Method::DELETE, &eighth), StatusCode::NOT_FOUND);
    assert_eq!(
        band.change(&band.owner, &eighth, &recording),
        StatusCode::NOT_FOUND
    );

    assert_eq!(band.call(Method::POST, &restore), StatusCode::NO_CONTENT);
    assert_eq!(band.december(), before);
}

#[test]
fn only_existing_occurrences_change() {
    let band = Band::new();
    let rehearsal = band.rehearsal();
    let calendar = band.calendar(&band.path, "Gigs");
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));

    for path in [
        on(&rehearsal, "2026-12-09"),
        on(&rehearsal, "9999-12-31"),
        on(&gig, "2026-12-05"),
    ] {
        let changes = json!({ "title": "Recording" });
        assert_eq!(
            band.change(&band.owner, &path, &changes),
            StatusCode::NOT_FOUND
        );
        assert_eq!(band.call(Method::DELETE, &path), StatusCode::NOT_FOUND);
    }
}

#[test]
fn a_new_schedule_keeps_the_exceptions_that_still_fit() {
    let band = Band::new();
    let rehearsal = band.rehearsal();
    for date in ["2026-12-08", "2026-12-15"] {
        band.call(Method::DELETE, &on(&rehearsal, date));
    }
    let mut every_other_week = weekly("2026-12-01");
    every_other_week["repeat"]["rule"] = "FREQ=WEEKLY;INTERVAL=2".into();

    for schedule in [every_other_week, weekly("2026-12-01")] {
        let changes = json!({ "schedule": schedule });
        band.change(&band.owner, &rehearsal.path, &changes);
    }

    let dates: Vec<_> = band
        .december_of(&rehearsal)
        .into_iter()
        .map(|(date, _)| date)
        .collect();
    assert_eq!(
        dates,
        ["2026-12-01", "2026-12-08", "2026-12-22", "2026-12-29"]
    );
}

#[test]
fn later_occurrences_change_without_the_earlier_ones() {
    let band = Band::new();
    let rehearsal = band.rehearsal();
    for (date, title) in [("2026-12-08", "Recording"), ("2026-12-22", "Party")] {
        let changes = json!({ "title": title });
        band.change(&band.owner, &on(&rehearsal, date), &changes);
    }

    let changes = json!({ "title": "Practice" });
    let (status, following) = band.change_following(&rehearsal, "2026-12-15", &changes);
    assert_eq!(status, StatusCode::NO_CONTENT);

    assert_eq!(
        band.december_of(&rehearsal),
        titled([("2026-12-01", "Rehearsal"), ("2026-12-08", "Recording")])
    );
    assert_eq!(
        band.december_of(&following),
        titled([
            ("2026-12-15", "Practice"),
            ("2026-12-22", "Party"),
            ("2026-12-29", "Practice")
        ])
    );
}

#[test]
fn later_occurrences_are_deleted_and_restored() {
    let band = Band::new();
    let rehearsal = band.rehearsal();
    let early = [("2026-12-01", "Rehearsal"), ("2026-12-08", "Rehearsal")];

    let (status, following) = band.remove_following(&rehearsal, "2026-12-15");
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(band.december().len(), early.len());
    assert_eq!(band.december_of(&rehearsal), titled(early));

    let restore = format!("{}/restore", following.path);
    assert_eq!(band.call(Method::POST, &restore), StatusCode::NO_CONTENT);
    assert_eq!(band.december().len(), 5);
}

#[test]
fn only_a_later_occurrence_has_following_ones() {
    let band = Band::new();
    let rehearsal = band.rehearsal();

    for date in ["2026-12-01", "2026-12-09"] {
        let (changed, _) = band.change_following(&rehearsal, date, &json!({ "title": "Practice" }));
        let (removed, _) = band.remove_following(&rehearsal, date);
        assert_eq!([changed, removed], [StatusCode::NOT_FOUND; 2]);
    }
    assert_eq!(band.december().len(), 5);
}

#[test]
fn a_failed_change_leaves_the_series_whole() {
    let band = Band::new();
    let rehearsal = band.rehearsal();
    let missing = json!({ "calendarId": "00000000-0000-4000-8000-000000000000" });

    let (status, _) = band.change_following(&rehearsal, "2026-12-15", &missing);
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(band.december_of(&rehearsal).len(), 5);
}
