use jiff::Timestamp;
use serde_json::{Value, json};

use crate::fixture::{
    ADA, BOB, all_day, at, calendar, copy, event, personal, shared, subscribed, weekly, with, zone,
};

fn reminders(events: Vec<Value>) -> Vec<String> {
    due(&copy(vec![personal(vec![calendar(10, "Private")], events)]))
}

fn due(copy: &hytte_client::LocalCopy) -> Vec<String> {
    let [after, until]: [Timestamp; 2] =
        ["2026-03-01T00:00:00Z", "2026-03-15T00:00:00Z"].map(|time| time.parse().unwrap());
    let due = copy.due_reminders(ADA, &zone(), after, until).unwrap();
    due.iter()
        .map(|reminder| format!("{} {}", reminder.time, reminder.occurrence.wording.title))
        .collect()
}

fn rehearsal() -> Value {
    let schedule = weekly("2026-03-02T10:00:00", "2026-03-02T11:00:00");
    event(20, 10, "Rehearsal", &schedule)
}

#[test]
fn the_calendar_decides_when_to_remind() {
    let holiday = event(21, 10, "Holiday", &all_day("2026-03-05", "2026-03-06"));

    assert_eq!(
        reminders(vec![rehearsal(), holiday]),
        [
            "2026-03-02T08:50:00Z Rehearsal",
            "2026-03-05T08:00:00Z Holiday",
            "2026-03-09T08:50:00Z Rehearsal",
        ]
    );
}

#[test]
fn own_reminders_replace_those_of_the_calendar() {
    let several = with(rehearsal(), "reminders", json!([0, 1440]));
    assert_eq!(
        reminders(vec![several]),
        [
            "2026-03-01T09:00:00Z Rehearsal",
            "2026-03-02T09:00:00Z Rehearsal",
            "2026-03-08T09:00:00Z Rehearsal",
            "2026-03-09T09:00:00Z Rehearsal",
        ]
    );

    let none = with(rehearsal(), "reminders", json!([]));
    assert_eq!(reminders(vec![none]), [""; 0]);
}

#[test]
fn declined_dates_do_not_remind() {
    let answers = json!([{ "userId": ADA, "answer": "no", "date": "2026-03-09" }]);

    assert_eq!(
        reminders(vec![with(rehearsal(), "answers", answers)]),
        ["2026-03-02T08:50:00Z Rehearsal"]
    );
}

#[test]
fn events_for_others_remind_only_when_wanted() {
    let audience = json!({ "kind": "chosen", "members": [BOB] });
    let for_bob = with(rehearsal(), "audience", audience);

    assert_eq!(reminders(vec![for_bob.clone()]), [""; 0]);
    assert_eq!(
        reminders(vec![with(for_bob, "reminders", json!([10]))]).len(),
        2
    );
}

#[test]
fn a_calendar_in_two_projects_reminds_once() {
    let schedule = at("2026-03-02T10:00:00", "2026-03-02T11:00:00");
    let projects = vec![
        personal(
            vec![subscribed(10, 1, "edit")],
            vec![event(20, 10, "Lecture", &schedule)],
        ),
        shared(
            "Band",
            vec![subscribed(11, 1, "details")],
            vec![event(21, 11, "Lecture", &schedule)],
        ),
    ];

    assert_eq!(due(&copy(projects)), ["2026-03-02T08:50:00Z Lecture"]);
}
