#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use hytte_core::{Range, Span};
use serde_json::{Value, json};

fn range(from: &str, to: &str, zone: &str) -> Range {
    Range::new(
        from.parse().unwrap(),
        to.parse().unwrap(),
        zone.parse().unwrap(),
    )
    .unwrap()
}

fn all_day(start: &str, end: &str) -> Value {
    json!({ "kind": "allDay", "start": start, "end": end })
}

fn timed(start: (&str, &str), end: (&str, &str)) -> Value {
    let moment = |(local, zone)| json!({ "local": local, "zone": zone });
    json!({ "kind": "timed", "start": moment(start), "end": moment(end) })
}

fn span(value: Value) -> Span {
    serde_json::from_value(value).unwrap()
}

#[test]
fn spans_survive_a_round_trip() {
    let flight = timed(
        ("2026-03-28T22:15:00", "Europe/Berlin"),
        ("2026-03-29T17:40:00", "Asia/Tokyo"),
    );
    for value in [all_day("2026-12-24", "2026-12-27"), flight] {
        assert_eq!(serde_json::to_value(span(value.clone())).unwrap(), value);
    }
}

#[test]
fn an_end_in_an_earlier_local_time_is_fine_when_the_zone_makes_it_later() {
    span(timed(
        ("2026-06-01T10:00:00", "Asia/Tokyo"),
        ("2026-06-01T09:00:00", "Europe/Berlin"),
    ));
}

#[test]
fn invalid_spans_are_rejected() {
    let berlin = "Europe/Berlin";
    for value in [
        all_day("2026-12-24", "2026-12-24"),
        all_day("2026-02-30", "2026-03-01"),
        all_day("1500-01-01", "1500-01-02"),
        timed(
            ("2026-06-01T10:00:00", berlin),
            ("2026-06-01T09:00:00", berlin),
        ),
        timed(
            ("2026-06-01T10:00:00", "Europe/Atlantis"),
            ("2026-06-01T11:00:00", berlin),
        ),
        timed(
            ("2026-06-01T10:00:00", "+02:00"),
            ("2026-06-01T11:00:00", berlin),
        ),
    ] {
        assert!(
            serde_json::from_value::<Span>(value.clone()).is_err(),
            "{value}"
        );
    }
}

#[test]
fn all_day_events_stay_on_their_day_in_every_zone() {
    let christmas = span(all_day("2026-12-25", "2026-12-26"));
    for zone in ["Pacific/Kiritimati", "Europe/Berlin", "Pacific/Pago_Pago"] {
        assert!(!christmas.overlaps(&range("2026-12-24", "2026-12-25", zone)));
        assert!(christmas.overlaps(&range("2026-12-25", "2026-12-26", zone)));
        assert!(!christmas.overlaps(&range("2026-12-26", "2026-12-27", zone)));
    }
}

#[test]
fn timed_events_move_with_the_zone_of_the_viewer() {
    let berlin = "Europe/Berlin";
    let evening = span(timed(
        ("2026-06-01T23:00:00", berlin),
        ("2026-06-01T23:30:00", berlin),
    ));

    assert!(evening.overlaps(&range("2026-06-01", "2026-06-02", berlin)));
    assert!(!evening.overlaps(&range("2026-06-02", "2026-06-03", berlin)));
    assert!(evening.overlaps(&range("2026-06-02", "2026-06-03", "Asia/Tokyo")));
}

#[test]
fn an_event_that_ends_at_midnight_is_not_on_the_next_day() {
    let berlin = "Europe/Berlin";
    let party = span(timed(
        ("2026-06-01T20:00:00", berlin),
        ("2026-06-02T00:00:00", berlin),
    ));
    let moment = span(timed(
        ("2026-06-02T00:00:00", berlin),
        ("2026-06-02T00:00:00", berlin),
    ));
    let next_day = range("2026-06-02", "2026-06-03", berlin);

    assert!(!party.overlaps(&next_day));
    assert!(moment.overlaps(&next_day));
}

#[test]
fn an_all_day_event_starts_at_midnight_of_the_viewer() {
    let span: Span = serde_json::from_value(
        json!({ "kind": "allDay", "start": "2026-12-05", "end": "2026-12-06" }),
    )
    .unwrap();
    let starts_at = |zone: &str| span.starts_at(&zone.parse().unwrap()).to_string();
    assert_eq!(starts_at("Europe/Berlin"), "2026-12-04T23:00:00Z");
    assert_eq!(starts_at("America/New_York"), "2026-12-05T05:00:00Z");
}

#[test]
fn a_range_covers_one_day_to_one_leap_year() {
    let is_valid = |from: &str, to: &str| {
        let zone = "Europe/Berlin".parse().unwrap();
        Range::new(from.parse().unwrap(), to.parse().unwrap(), zone).is_ok()
    };
    assert!(is_valid("2028-01-01", "2028-01-02"));
    assert!(is_valid("2028-01-01", "2029-01-01"));
    assert!(!is_valid("2028-01-01", "2028-01-01"));
    assert!(!is_valid("2028-01-02", "2028-01-01"));
    assert!(!is_valid("2028-01-01", "2029-01-02"));
}
