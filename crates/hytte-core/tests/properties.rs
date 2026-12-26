#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use std::collections::BTreeMap;

use hytte_core::{Date, Occurrence, Range, Schedule, Zone};
use proptest::prelude::*;
use serde_json::{Value, json};

const ZONES: [&str; 5] = [
    "Europe/Berlin",
    "America/New_York",
    "Asia/Kolkata",
    "Australia/Lord_Howe",
    "Pacific/Kiritimati",
];

fn date(days: i64) -> Date {
    let start: Date = "2024-01-01".parse().unwrap();
    start + jiff::Span::new().days(days)
}

fn days() -> impl Strategy<Value = Date> {
    (0..1500_i64).prop_map(date)
}

fn zone() -> impl Strategy<Value = &'static str> {
    prop::sample::select(&ZONES)
}

fn span() -> impl Strategy<Value = Value> {
    let all_day = (days(), 1..5_i64).prop_map(|(start, length)| {
        json!({"kind": "allDay", "start": start, "end": start + jiff::Span::new().days(length)})
    });
    let timed = (days(), 0..24_i8, 0..60_i8, 0..3000_i64, zone()).prop_map(
        |(day, hour, minute, length, zone)| {
            let start = day.at(hour, minute, 0, 0);
            let end = start + jiff::Span::new().minutes(length);
            json!({
                "kind": "timed",
                "start": {"local": start, "zone": zone},
                "end": {"local": end, "zone": zone},
            })
        },
    );
    prop_oneof![all_day, timed]
}

fn repeat() -> impl Strategy<Value = Value> {
    let frequency = prop::sample::select(&["DAILY", "WEEKLY", "MONTHLY", "YEARLY"]);
    let end = prop_oneof![
        Just(json!({"kind": "never"})),
        (1..40_u32).prop_map(|count| json!({"kind": "count", "count": count})),
        (1500..3000_i64).prop_map(|days| json!({"kind": "until", "date": date(days)})),
    ];
    (frequency, 1..5_u8, end).prop_map(|(frequency, interval, end)| {
        json!({"rule": format!("FREQ={frequency};INTERVAL={interval}"), "end": end})
    })
}

fn repeating() -> impl Strategy<Value = Schedule> {
    (span(), repeat()).prop_map(|(span, repeat)| {
        serde_json::from_value(json!({"span": span, "repeat": repeat})).unwrap()
    })
}

fn dates_in(schedule: &Schedule, from: Date, days: i64, zone: &str) -> Vec<Date> {
    occurrences(schedule, from, days, zone)
        .into_iter()
        .map(|occurrence| occurrence.date)
        .collect()
}

fn occurrences(schedule: &Schedule, from: Date, days: i64, zone: &str) -> Vec<Occurrence> {
    let to = from + jiff::Span::new().days(days);
    let zone: Zone = zone.parse().unwrap();
    schedule.occurrences(&Range::new(from, to, zone).unwrap(), &BTreeMap::new())
}

proptest! {
    #[test]
    fn neighbouring_ranges_show_the_same_as_one_long_range(
        schedule in repeating(), from in days(), first in 1..180_i64, second in 1..180_i64,
        zone in zone(),
    ) {
        let middle = from + jiff::Span::new().days(first);
        let mut parts = dates_in(&schedule, from, first, zone);
        parts.extend(dates_in(&schedule, middle, second, zone));
        parts.sort_unstable();
        parts.dedup();
        prop_assert_eq!(parts, dates_in(&schedule, from, first + second, zone));
    }

    #[test]
    fn splitting_a_series_keeps_every_occurrence(
        schedule in repeating(), from in days(), zone in zone(), index in 0..20_usize,
    ) {
        let all = occurrences(&schedule, from, 366, zone);
        prop_assume!(index < all.len());
        let date = all.get(index).unwrap().date;
        if let Some((before, after)) = schedule.split(date) {
            let mut parts = occurrences(&before, from, 366, zone);
            prop_assert!(parts.iter().all(|occurrence| occurrence.date < date));
            parts.extend(occurrences(&after, from, 366, zone));
            prop_assert_eq!(parts, all);
        } else {
            prop_assert_eq!(date, schedule.span().first_day());
        }
    }

    #[test]
    fn every_occurrence_starts_on_its_date_and_can_be_changed(
        schedule in repeating(), from in days(), zone in zone(),
    ) {
        for Occurrence { date, span } in occurrences(&schedule, from, 366, zone) {
            prop_assert_eq!(span.first_day(), date);
            prop_assert!(schedule.repeats_on(date));
            let alone = schedule.occurrence_on(date, &BTreeMap::new());
            prop_assert_eq!(alone, Some(Occurrence { date, span }));
        }
    }

    #[test]
    fn daily_events_match_plain_counting(start in days(), interval in 1..9_i64) {
        let schedule: Schedule = serde_json::from_value(json!({
            "span": {"kind": "allDay", "start": start, "end": start.tomorrow().unwrap()},
            "repeat": {"rule": format!("FREQ=DAILY;INTERVAL={interval}"), "end": {"kind": "never"}},
        })).unwrap();
        let expected: Vec<Date> = (0..100)
            .step_by(usize::try_from(interval).unwrap())
            .map(|days| start + jiff::Span::new().days(days))
            .collect();
        prop_assert_eq!(dates_in(&schedule, start, 100, "Europe/Berlin"), expected);
    }

    #[test]
    fn a_schedule_survives_being_saved(schedule in repeating()) {
        let saved = serde_json::to_string(&schedule).unwrap();
        prop_assert_eq!(serde_json::from_str::<Schedule>(&saved).unwrap(), schedule);
    }
}
