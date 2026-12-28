use std::sync::Arc;

use hytte_client::core::{Range, Zone};
use hytte_client::types::{Calendar, SyncedEvent, UserId};
use hytte_client::{DevicePreferences, LocalCopy, Occurrence, Project};
use jiff::civil::date;
use serde_json::{Value, json};
use uuid::Uuid;

pub const ADA: UserId = UserId(Uuid::from_u128(1));
pub const BOB: UserId = UserId(Uuid::from_u128(2));

pub fn zone() -> Zone {
    "Europe/Berlin".parse().unwrap()
}

pub const fn id(number: u128) -> Uuid {
    Uuid::from_u128(number)
}

pub fn calendar(number: u128, name: &str) -> Value {
    json!({
        "id": id(number),
        "name": name,
        "color": "#33b679",
        "preferences": { "reminders": { "timed": [10], "allDay": [-540] } },
    })
}

pub fn subscribed(number: u128, subscription: u128, access: &str) -> Value {
    let mut calendar = calendar(number, "University");
    calendar["subscription"] = json!({ "id": id(subscription), "access": access });
    calendar
}

pub fn event(number: u128, calendar: u128, title: &str, schedule: &Value) -> Value {
    json!({
        "id": id(number),
        "calendarId": id(calendar),
        "title": title,
        "location": "",
        "description": "",
        "schedule": schedule,
        "audience": { "kind": "everyone" },
        "exceptions": [],
        "answers": [],
        "extras": [],
        "locked": false,
    })
}

pub fn with(mut event: Value, field: &str, value: Value) -> Value {
    event[field] = value;
    event
}

pub fn at(start: &str, end: &str) -> Value {
    json!({ "span": {
        "kind": "timed",
        "start": { "local": start, "zone": "Europe/Berlin" },
        "end": { "local": end, "zone": "Europe/Berlin" },
    } })
}

pub fn weekly(start: &str, end: &str) -> Value {
    with(
        at(start, end),
        "repeat",
        json!({ "rule": "FREQ=WEEKLY", "end": { "kind": "never" } }),
    )
}

pub fn all_day(start: &str, end: &str) -> Value {
    json!({ "span": { "kind": "allDay", "start": start, "end": end } })
}

pub fn personal(calendars: Vec<Value>, events: Vec<Value>) -> Arc<Project> {
    project(
        json!({ "kind": "personal", "id": id(100) }),
        calendars,
        events,
    )
}

pub fn shared(name: &str, calendars: Vec<Value>, events: Vec<Value>) -> Arc<Project> {
    let details = json!({ "kind": "shared", "name": name, "id": id(200) });
    project(details, calendars, events)
}

fn project(details: Value, calendars: Vec<Value>, events: Vec<Value>) -> Arc<Project> {
    let details = with(with(details, "revision", json!(1)), "role", json!("owner"));
    let read = |calendar| Arc::new(serde_json::from_value::<Calendar>(calendar).unwrap());
    Arc::new(Project {
        details: serde_json::from_value(details).unwrap(),
        calendars: calendars.into_iter().map(read).collect(),
        events: events
            .into_iter()
            .map(|event| Arc::new(serde_json::from_value::<SyncedEvent>(event).unwrap().into()))
            .collect(),
    })
}

pub fn copy(projects: Vec<Arc<Project>>) -> LocalCopy {
    LocalCopy {
        projects,
        ..LocalCopy::default()
    }
}

pub fn march(copy: &LocalCopy, preferences: &DevicePreferences) -> Vec<Occurrence> {
    let range = Range::new(date(2026, 3, 1), date(2026, 4, 1), zone()).unwrap();
    copy.occurrences(preferences, &range, &zone())
}

pub fn titles(occurrences: &[Occurrence]) -> Vec<&str> {
    let titles = occurrences.iter();
    titles
        .map(|occurrence| occurrence.wording.title.as_str())
        .collect()
}
