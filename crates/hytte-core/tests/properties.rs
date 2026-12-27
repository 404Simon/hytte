#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use std::collections::BTreeMap;

use hytte_core::{
    Date, Exception, Occurrence, Range, Schedule, SearchIndex, SeenOccurrence, Wanted, Zone,
};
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

fn exceptions() -> impl Strategy<Value = Vec<(usize, Option<Value>)>> {
    prop::collection::vec((0..30_usize, prop::option::of(span())), 0..6)
}

fn with_exceptions(
    schedule: &Schedule,
    from: Date,
    changes: Vec<(usize, Option<Value>)>,
) -> BTreeMap<Date, Exception> {
    let dates = dates_in(schedule, from, 366, "Europe/Berlin");
    changes
        .into_iter()
        .filter_map(|(index, span)| {
            let exception = span.map_or(Exception::Cancelled, |span| {
                Exception::Moved(serde_json::from_value(span).unwrap())
            });
            Some((*dates.get(index)?, exception))
        })
        .collect()
}

fn seen_in_year_from(
    from: Date,
    schedule: &Schedule,
    exceptions: &BTreeMap<Date, Exception>,
    zone: &Zone,
) -> Vec<SeenOccurrence> {
    let to = from + jiff::Span::new().days(366);
    let range = Range::new(from, to, zone.clone()).unwrap();
    let mut seen: Vec<_> = schedule
        .occurrences(&range, exceptions)
        .iter()
        .map(|occurrence| occurrence.seen_from(zone))
        .collect();
    seen.sort_by_key(|seen| seen.start);
    seen
}

fn words() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec("[abAB]{1,3}", 0..5)
}

proptest! {
    #[test]
    fn a_text_is_found_when_every_word_starts_one_of_its_words(text in words(), query in words()) {
        let starts_a_word = |start: &String| {
            let start = start.to_lowercase();
            text.iter().any(|word| word.to_lowercase().starts_with(&start))
        };
        let expected = query.iter().all(starts_a_word);
        let found = SearchIndex::new([text.join(" ")]).find(&query.join(", "));
        prop_assert_eq!(!found.is_empty(), expected);
    }

    #[test]
    fn the_beginning_of_any_text_finds_it(text in any::<String>(), length in 0..40_usize) {
        let beginning: String = text.chars().take(length).collect();
        prop_assert_eq!(SearchIndex::new([text]).find(&beginning), [0]);
    }

    #[test]
    fn the_closest_occurrence_is_the_first_in_the_wanted_days(
        schedule in repeating(), changes in exceptions(), from in days(), length in 0..300_i64,
        zone in zone(),
    ) {
        let zone: Zone = zone.parse().unwrap();
        let exceptions = with_exceptions(&schedule, from, changes);
        let to = from + jiff::Span::new().days(length);
        let expected = seen_in_year_from(from, &schedule, &exceptions, &zone)
            .into_iter()
            .find(|seen| seen.last_day >= from && seen.first_day <= to);
        let wanted = Wanted {
            from: Some(from), to: Some(to), except: vec![], now: from.at(12, 0, 0, 0), zone,
        };
        let closest = schedule.closest(&wanted, &exceptions);
        prop_assert_eq!(closest.map(|seen| seen.start), expected.map(|seen| seen.start));
    }

    #[test]
    fn the_closest_occurrence_is_over_only_when_none_is_left(
        schedule in repeating(), changes in exceptions(), today in days(), hour in 0..24_i8,
        zone in zone(),
    ) {
        let zone: Zone = zone.parse().unwrap();
        let exceptions = with_exceptions(&schedule, today, changes);
        let now = today.at(hour, 0, 0, 0);
        let next = seen_in_year_from(today, &schedule, &exceptions, &zone)
            .into_iter()
            .find(|seen| seen.end > now);
        let wanted = Wanted { from: None, to: None, except: vec![], now, zone };
        let closest = schedule.closest(&wanted, &exceptions);
        if let Some(next) = next {
            prop_assert_eq!(closest.map(|seen| seen.start), Some(next.start));
        } else if let Some(closest) = closest {
            let in_a_year = today + jiff::Span::new().days(365);
            prop_assert!(closest.end <= now || closest.first_day >= in_a_year);
        }
    }

    #[test]
    fn an_excluded_date_counts_as_cancelled(
        schedule in repeating(), changes in exceptions(), today in days(), zone in zone(),
    ) {
        let zone: Zone = zone.parse().unwrap();
        let mut exceptions = with_exceptions(&schedule, today, changes);
        let mut wanted = Wanted {
            from: None, to: None, except: vec![], now: today.at(12, 0, 0, 0), zone,
        };
        if let Some(closest) = schedule.closest(&wanted, &exceptions) {
            wanted.except.push(closest.date);
            let excluded = schedule.closest(&wanted, &exceptions);
            wanted.except.clear();
            exceptions.insert(closest.date, Exception::Cancelled);
            prop_assert_eq!(excluded, schedule.closest(&wanted, &exceptions));
        }
    }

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
