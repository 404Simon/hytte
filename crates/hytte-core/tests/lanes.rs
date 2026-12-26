#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use hytte_core::{Date, Occurrence, Place, SeenOccurrence, Zone, place_in_lanes};
use proptest::prelude::*;
use serde_json::{Value, json};

const MONDAY: &str = "2026-12-14";

fn date(value: &str) -> Date {
    value.parse().unwrap()
}

fn seen(span: Value, zone: &str) -> SeenOccurrence {
    let zone: Zone = zone.parse().unwrap();
    Occurrence {
        date: date(MONDAY),
        span: serde_json::from_value(span).unwrap(),
    }
    .seen_from(&zone)
}

fn all_day(start: &str, end: &str) -> SeenOccurrence {
    seen(
        json!({"kind": "allDay", "start": start, "end": end}),
        "Europe/Berlin",
    )
}

fn timed(start: &str, end: &str, viewer: &str) -> SeenOccurrence {
    let at = |local| json!({"local": local, "zone": "Europe/Berlin"});
    seen(
        json!({"kind": "timed", "start": at(start), "end": at(end)}),
        viewer,
    )
}

fn covered(occurrence: &SeenOccurrence) -> [String; 2] {
    [occurrence.first_day, occurrence.last_day].map(|day| day.to_string())
}

const fn place(index: usize, lane: usize, first_column: i32, last_column: i32) -> Place {
    Place {
        index,
        lane,
        first_column,
        last_column,
    }
}

#[test]
fn an_all_day_event_ends_on_the_day_before_its_end() {
    let trip = all_day("2026-12-28", "2027-01-02");
    assert_eq!(covered(&trip), ["2026-12-28", "2027-01-01"]);
    assert!(trip.ribbon && trip.all_day);
}

#[test]
fn a_party_past_midnight_stays_on_its_evening() {
    let party = timed(
        "2026-12-31T20:00:00",
        "2027-01-01T03:00:00",
        "Europe/Berlin",
    );
    assert_eq!(covered(&party), ["2026-12-31", "2026-12-31"]);
    assert!(!party.ribbon);
}

#[test]
fn a_timed_event_of_a_whole_day_becomes_a_ribbon() {
    let camp = timed(
        "2026-12-14T00:00:00",
        "2026-12-16T00:00:00",
        "Europe/Berlin",
    );
    assert_eq!(covered(&camp), ["2026-12-14", "2026-12-15"]);
    assert!(camp.ribbon && !camp.all_day);
}

#[test]
fn the_viewer_sees_local_time() {
    let call = timed(
        "2026-12-14T02:00:00",
        "2026-12-14T03:00:00",
        "America/New_York",
    );
    assert_eq!(call.start.to_string(), "2026-12-13T20:00:00");
    assert_eq!(covered(&call), ["2026-12-13", "2026-12-13"]);
}

#[test]
fn long_events_come_first_and_free_lanes_are_reused() {
    let occurrences = [
        timed(
            "2026-12-14T09:00:00",
            "2026-12-14T10:00:00",
            "Europe/Berlin",
        ),
        all_day("2026-12-12", "2026-12-16"),
        all_day("2026-12-16", "2026-12-24"),
        timed(
            "2026-12-15T09:00:00",
            "2026-12-15T10:00:00",
            "Europe/Berlin",
        ),
        all_day("2026-12-21", "2026-12-22"),
    ];
    assert_eq!(
        place_in_lanes(&occurrences, date(MONDAY), 7),
        [
            place(1, 0, 0, 1),
            place(2, 0, 2, 6),
            place(0, 1, 0, 0),
            place(3, 1, 1, 1),
        ]
    );
}

proptest! {
    #[test]
    fn events_on_the_same_day_never_share_a_lane(
        events in prop::collection::vec((0..14_i64, 1..6_i64), 0..15),
    ) {
        let start = date("2026-12-08");
        let day = |days| (start + jiff::Span::new().days(days)).to_string();
        let occurrences: Vec<_> = events
            .iter()
            .map(|(first, length)| all_day(&day(*first), &day(first + length)))
            .collect();
        let places = place_in_lanes(&occurrences, date(MONDAY), 7);
        for column in 0..7 {
            let mut lanes: Vec<_> = places
                .iter()
                .filter(|place| (place.first_column..=place.last_column).contains(&column))
                .map(|place| place.lane)
                .collect();
            let shown = lanes.len();
            lanes.sort_unstable();
            lanes.dedup();
            prop_assert_eq!(lanes.len(), shown);

            let monday = date(MONDAY);
            let today = monday + jiff::Span::new().days(column);
            let expected = occurrences
                .iter()
                .filter(|event| (event.first_day..=event.last_day).contains(&today))
                .count();
            prop_assert_eq!(shown, expected);
        }
    }
}
