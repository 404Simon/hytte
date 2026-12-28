use std::collections::HashMap;

use hytte_client::types::{Answer, Member};
use hytte_client::{AnswerFilter, Filters, Found, Query, Repetition, Search};
use jiff::civil::date;
use serde_json::{Value, json};

use crate::fixture::{ADA, BOB, at, calendar, event, shared, weekly, with, zone};

fn find(events: Vec<Value>, text: &str, filters: &Filters) -> Found {
    search(events, text, filters).unwrap()
}

fn search(events: Vec<Value>, text: &str, filters: &Filters) -> Option<Found> {
    let project = shared("Band", vec![calendar(10, "Gigs")], events);
    let members: Vec<Member> = serde_json::from_value(json!([
        { "id": ADA, "name": "Ada", "email": "ada@example.org", "role": "owner" },
        { "id": BOB, "name": "Bob", "email": "bob@example.org", "role": "viewer" },
    ]))
    .unwrap();
    let members = HashMap::from([(project.id(), members)]);
    Search::new(vec![project], "Personal").find(&Query {
        text,
        filters,
        own_email: "ada@example.org",
        members: &members,
        now: date(2026, 3, 11).at(12, 0, 0, 0),
        zone: &zone(),
    })
}

fn starts(found: &Found) -> [Vec<String>; 2] {
    [&found.upcoming, &found.past].map(|occurrences| {
        let starts = occurrences.iter().map(|occurrence| {
            let day = occurrence.seen.first_day.strftime("%d");
            format!("{day} {}", occurrence.wording.title)
        });
        starts.collect()
    })
}

fn rehearsal() -> Value {
    let schedule = weekly("2026-03-02T10:00:00", "2026-03-02T11:00:00");
    event(20, 10, "Rehearsal", &schedule)
}

fn concert(number: u128, day: u8) -> Value {
    let [start, end] = [19, 22].map(|hour| format!("2026-03-{day:02}T{hour}:00:00"));
    event(number, 10, "Café concert", &at(&start, &end))
}

#[test]
fn a_blank_text_without_filters_searches_nothing() {
    let filters = Filters {
        repetition: Repetition::Repeating,
        ..Filters::default()
    };
    assert!(search(vec![rehearsal()], " ", &Filters::default()).is_none());
    assert!(search(vec![rehearsal()], " ", &filters).is_some());
}

#[test]
fn past_and_upcoming_events_are_apart_and_the_closest_come_first() {
    let events = vec![
        concert(21, 5),
        concert(22, 20),
        concert(23, 10),
        concert(24, 14),
    ];

    let found = find(events, "cafe", &Filters::default());

    assert_eq!(
        starts(&found),
        [
            vec!["14 Café concert", "20 Café concert"],
            vec!["10 Café concert", "05 Café concert"]
        ]
    );
}

#[test]
fn a_series_shows_its_next_date() {
    let found = find(vec![rehearsal()], "band rehearsal", &Filters::default());

    assert_eq!(starts(&found), [vec!["16 Rehearsal"], vec![]]);
}

#[test]
fn a_date_with_its_own_title_is_found_alone() {
    let changes = json!([
        { "date": "2026-03-23", "cancelled": false, "changes": { "title": "Recording" } },
    ]);

    let found = find(
        vec![with(rehearsal(), "exceptions", changes)],
        "recording",
        &Filters::default(),
    );

    assert_eq!(starts(&found), [vec!["23 Recording"], vec![]]);
}

#[test]
fn filters_narrow_the_events() {
    let answers = json!([{ "userId": ADA, "answer": "yes" }]);
    let events = || {
        vec![
            with(rehearsal(), "answers", answers.clone()),
            concert(21, 20),
        ]
    };
    let count = |filters: Filters| {
        assert_eq!(filters.count(), 1);
        starts(&find(events(), "", &filters)).concat()
    };

    let repeating = Filters {
        repetition: Repetition::Repeating,
        ..Filters::default()
    };
    assert_eq!(count(repeating), ["16 Rehearsal"]);
    let single = Filters {
        repetition: Repetition::Single,
        ..Filters::default()
    };
    assert_eq!(count(single), ["20 Café concert"]);
    let accepted = Filters {
        answer: AnswerFilter::Is(Some(Answer::Yes)),
        ..Filters::default()
    };
    assert_eq!(count(accepted), ["16 Rehearsal"]);
    let open = Filters {
        answer: AnswerFilter::Is(None),
        ..Filters::default()
    };
    assert_eq!(count(open), ["20 Café concert"]);
    let period = Filters {
        from: Some(date(2026, 3, 17)),
        to: Some(date(2026, 3, 21)),
        ..Filters::default()
    };
    assert_eq!(count(period), ["20 Café concert"]);
    let stranger = Filters {
        email: Some("eve@example.org".to_owned()),
        ..Filters::default()
    };
    assert_eq!(count(stranger), [""; 0]);
}
