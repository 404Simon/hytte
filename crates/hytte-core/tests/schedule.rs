#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use std::collections::BTreeMap;

use hytte_core::{Date, Exception, Occurrence, Pattern, Range, Rule, Schedule, Span, Unit, Wanted};
use serde_json::{Value, json};

const BERLIN: &str = "Europe/Berlin";

fn date(value: &str) -> Date {
    value.parse().unwrap()
}

fn range(from: &str, to: &str) -> Range {
    Range::new(date(from), date(to), BERLIN.parse().unwrap()).unwrap()
}

fn never() -> Value {
    json!({ "kind": "never" })
}

fn all_day(start: &str, rule: &str, end: &Value) -> Value {
    let next = date(start).tomorrow().unwrap();
    json!({
        "span": { "kind": "allDay", "start": start, "end": next },
        "repeat": { "rule": rule, "end": end }
    })
}

fn timed(day: &str, from: &str, to: &str) -> Span {
    let moment = |time| json!({ "local": format!("{day}T{time}:00"), "zone": BERLIN });
    serde_json::from_value(json!({ "kind": "timed", "start": moment(from), "end": moment(to) }))
        .unwrap()
}

fn schedule(value: Value) -> Schedule {
    serde_json::from_value(value).unwrap()
}

fn weekly(day: &str, end: &Value) -> Schedule {
    schedule(json!({
        "span": timed(day, "09:00", "10:00"),
        "repeat": { "rule": "FREQ=WEEKLY", "end": end }
    }))
}

fn dates(schedule: &Schedule, range: &Range) -> Vec<String> {
    dates_of(&schedule.occurrences(range, &BTreeMap::new()))
}

fn dates_of(occurrences: &[Occurrence]) -> Vec<String> {
    occurrences
        .iter()
        .map(|occurrence| occurrence.date.to_string())
        .collect()
}

#[test]
fn rules_follow_rfc_5545() {
    let year = range("2026-01-01", "2027-01-01");
    for (start, rule, expected) in [
        (
            "2026-01-01",
            "FREQ=DAILY;INTERVAL=100",
            vec!["2026-01-01", "2026-04-11", "2026-07-20", "2026-10-28"],
        ),
        (
            "2026-10-05",
            "FREQ=WEEKLY;INTERVAL=4;BYDAY=MO,FR",
            vec![
                "2026-10-05",
                "2026-10-09",
                "2026-11-02",
                "2026-11-06",
                "2026-11-30",
                "2026-12-04",
                "2026-12-28",
            ],
        ),
        (
            "2026-08-31",
            "FREQ=MONTHLY",
            vec!["2026-08-31", "2026-10-31", "2026-12-31"],
        ),
        (
            "2026-09-25",
            "FREQ=MONTHLY;BYDAY=-1FR",
            vec!["2026-09-25", "2026-10-30", "2026-11-27", "2026-12-25"],
        ),
        (
            "2026-10-30",
            "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1",
            vec!["2026-10-30", "2026-11-30", "2026-12-31"],
        ),
        (
            "2024-11-28",
            "FREQ=YEARLY;BYMONTH=11;BYDAY=4TH",
            vec!["2026-11-26"],
        ),
    ] {
        let schedule = schedule(all_day(start, rule, &never()));
        assert_eq!(dates(&schedule, &year), expected, "{rule}");
    }
}

#[test]
fn schedules_survive_a_round_trip() {
    for end in [
        never(),
        json!({ "kind": "count", "count": 3 }),
        json!({ "kind": "until", "date": "2027-01-01" }),
    ] {
        let value = all_day("2026-10-05", "FREQ=WEEKLY;BYDAY=MO,FR", &end);
        assert_eq!(
            serde_json::to_value(schedule(value.clone())).unwrap(),
            value
        );
    }
}

#[test]
fn repetition_ends_after_a_count_or_on_a_day() {
    let december = range("2026-12-01", "2027-01-01");
    let expected = ["2026-12-01", "2026-12-08", "2026-12-15"];

    let counted = weekly("2026-12-01", &json!({ "kind": "count", "count": 3 }));
    let until = weekly(
        "2026-12-01",
        &json!({ "kind": "until", "date": "2026-12-15" }),
    );

    assert_eq!(dates(&counted, &december), expected);
    assert_eq!(dates(&until, &december), expected);
}

#[test]
fn a_meeting_keeps_its_local_time_when_the_clocks_change() {
    let meeting = weekly("2026-03-22", &never());
    let occurrences = meeting.occurrences(&range("2026-03-22", "2026-03-30"), &BTreeMap::new());

    let spans: Vec<_> = occurrences.into_iter().map(|one| one.span).collect();
    assert_eq!(
        spans,
        [
            timed("2026-03-22", "09:00", "10:00"),
            timed("2026-03-29", "09:00", "10:00")
        ]
    );
}

#[test]
fn an_occurrence_in_the_skipped_hour_is_still_shown() {
    let night = schedule(json!({
        "span": timed("2026-03-22", "02:15", "02:45"),
        "repeat": { "rule": "FREQ=WEEKLY", "end": never() }
    }));

    assert_eq!(
        dates(&night, &range("2026-03-29", "2026-03-30")),
        ["2026-03-29"]
    );
}

#[test]
fn a_long_occurrence_shows_until_its_last_day() {
    let trip = schedule(json!({
        "span": { "kind": "allDay", "start": "2026-01-01", "end": "2026-01-11" },
        "repeat": { "rule": "FREQ=MONTHLY", "end": never() }
    }));

    assert_eq!(
        dates(&trip, &range("2026-02-10", "2026-02-11")),
        ["2026-02-01"]
    );
    assert_eq!(
        dates(&trip, &range("2026-02-11", "2026-02-12")),
        Vec::<String>::new()
    );
}

#[test]
fn single_occurrences_are_cancelled_and_moved() {
    let meeting = weekly("2026-12-01", &never());
    let exceptions = BTreeMap::from([
        (date("2026-12-08"), Exception::Cancelled),
        (
            date("2026-12-15"),
            Exception::Moved(timed("2027-02-03", "18:00", "19:00")),
        ),
    ]);

    let december = meeting.occurrences(&range("2026-12-01", "2026-12-24"), &exceptions);
    let february = meeting.occurrences(&range("2027-02-03", "2027-02-04"), &exceptions);

    assert_eq!(dates_of(&december), ["2026-12-01", "2026-12-22"]);
    assert_eq!(
        february,
        [Occurrence {
            date: date("2026-12-15"),
            span: timed("2027-02-03", "18:00", "19:00")
        }]
    );
    let on = |day| {
        meeting
            .occurrence_on(date(day), &exceptions)
            .map(|occurrence| occurrence.span)
    };
    assert_eq!(on("2026-12-08"), None);
    assert_eq!(on("2026-12-09"), None);
    assert_eq!(
        on("2026-12-15"),
        Some(timed("2027-02-03", "18:00", "19:00"))
    );
}

#[test]
fn a_rule_tells_its_pattern() {
    let pattern = |rule: &str| {
        let Pattern { unit, interval } = rule.parse::<Rule>().unwrap().pattern();
        (unit, interval)
    };
    assert_eq!(pattern("FREQ=DAILY"), (Unit::Day, 1));
    assert_eq!(pattern("FREQ=WEEKLY;INTERVAL=2;BYDAY=TU"), (Unit::Week, 2));
    assert_eq!(pattern("FREQ=MONTHLY"), (Unit::Month, 1));
    assert_eq!(pattern("FREQ=YEARLY"), (Unit::Year, 1));
}

#[test]
fn splitting_changes_no_occurrence() {
    let year = range("2026-01-01", "2027-01-01");
    for end in [
        never(),
        json!({ "kind": "count", "count": 10 }),
        json!({ "kind": "until", "date": "2026-12-20" }),
    ] {
        for rule in [
            "FREQ=DAILY;INTERVAL=3",
            "FREQ=WEEKLY;INTERVAL=2;BYDAY=TH,SU",
        ] {
            let whole = schedule(all_day("2026-10-01", rule, &end));
            let all = dates(&whole, &year);
            let (first, second) = whole.split(date(&all[3])).unwrap();

            assert_eq!(dates(&first, &year), all[..3], "{rule} {end}");
            assert_eq!(dates(&second, &year), all[3..], "{rule} {end}");
        }
    }
}

#[test]
fn only_later_occurrences_split() {
    let meeting = weekly("2026-12-01", &never());

    assert!(meeting.split(date("2026-12-01")).is_none());
    assert!(meeting.split(date("2026-12-02")).is_none());
}

#[test]
fn invalid_repetitions_are_rejected() {
    for (rule, end) in [
        ("FREQ=HOURLY", never()),
        ("FREQ=DAILY;BYHOUR=9,17", never()),
        ("FREQ=DAILY;COUNT=3", never()),
        ("FREQ=DAILY;UNTIL=20270101", never()),
        ("FREQ=DAILY;INTERVAL=0", never()),
        ("FREQ=SOMETIMES", never()),
        ("FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=30", never()),
        ("FREQ=WEEKLY;BYDAY=MO", never()),
        ("FREQ=DAILY", json!({ "kind": "count", "count": 0 })),
        (
            "FREQ=DAILY",
            json!({ "kind": "until", "date": "2026-11-30" }),
        ),
    ] {
        let value = all_day("2026-12-01", rule, &end);
        assert!(
            serde_json::from_value::<Schedule>(value).is_err(),
            "{rule} {end}"
        );
    }
}

#[test]
fn a_series_beyond_the_supported_years_never_ends() {
    let until = |date| weekly("2026-12-01", &json!({ "kind": "until", "date": date }));

    assert_eq!(until("2401-01-01"), weekly("2026-12-01", &never()));
    assert_ne!(until("2400-12-31"), weekly("2026-12-01", &never()));
}

#[test]
fn nothing_repeats_beyond_the_supported_years() {
    let daily = schedule(all_day("2026-12-01", "FREQ=DAILY", &never()));

    assert!(daily.repeats_on(date("2400-12-31")));
    for day in ["2401-01-01", "9999-12-31"] {
        assert!(!daily.repeats_on(date(day)));
        assert_eq!(daily.occurrence_on(date(day), &BTreeMap::new()), None);
    }
}

#[test]
fn a_schedule_is_over_after_its_last_occurrence() {
    let twice = json!({ "kind": "count", "count": 2 });
    let endless = weekly("2026-12-01", &never());
    let counted = weekly("2026-12-01", &twice);
    let single = Schedule::from(timed("2026-12-01", "09:00", "10:00"));

    assert!(!endless.is_over(date("2030-01-01")));
    assert!(!counted.is_over(date("2026-12-08")));
    assert!(counted.is_over(date("2026-12-09")));
    assert!(!single.is_over(date("2026-12-01")));
    assert!(single.is_over(date("2026-12-02")));
}

#[test]
fn moving_one_date_moves_the_whole_series() {
    let meeting = weekly("2026-12-01", &json!({ "kind": "never" }));
    let moved = meeting
        .moved(date("2026-12-15"), &timed("2026-12-17", "20:00", "22:00"))
        .unwrap();
    assert_eq!(*moved.span(), timed("2026-12-03", "20:00", "22:00"));
    assert!(moved.repeats_on(date("2026-12-31")));
    assert!(!moved.repeats_on(date("2027-01-05")));
}

#[test]
fn the_next_occurrence_is_the_last_one_once_a_series_is_over() {
    let forever = weekly("2026-12-01", &json!({ "kind": "never" }));
    let twice = weekly("2026-12-01", &json!({ "kind": "count", "count": 2 }));
    let once = Schedule::from(timed("2026-12-01", "09:00", "10:00"));
    let next = |schedule: &Schedule| schedule.next_occurrence(date("2026-12-26")).date;
    assert_eq!(next(&forever), date("2026-12-29"));
    assert_eq!(next(&twice), date("2026-12-08"));
    assert_eq!(next(&once), date("2026-12-01"));
}

fn wanted(from: Option<&str>, to: Option<&str>) -> Wanted {
    Wanted {
        from: from.map(date),
        to: to.map(date),
        except: vec![],
        now: "2026-03-10T09:30:00".parse().unwrap(),
        zone: BERLIN.parse().unwrap(),
    }
}

fn closest(schedule: &Schedule, wanted: &Wanted) -> Option<String> {
    let seen = schedule.closest(wanted, &BTreeMap::new())?;
    Some(seen.date.to_string())
}

#[test]
fn the_closest_occurrence_is_the_next_or_else_the_last_one() {
    let endless = weekly("2026-03-03", &never());
    let over = weekly("2026-01-06", &json!({ "kind": "count", "count": 3 }));
    let any_time = wanted(None, None);
    assert_eq!(closest(&endless, &any_time).unwrap(), "2026-03-10");
    let after_it_ended = Wanted {
        now: "2026-03-10T10:00:00".parse().unwrap(),
        ..any_time.clone()
    };
    assert_eq!(closest(&endless, &after_it_ended).unwrap(), "2026-03-17");
    assert_eq!(closest(&over, &any_time).unwrap(), "2026-01-20");
}

#[test]
fn the_closest_occurrence_stays_inside_the_wanted_days() {
    let series = weekly("2026-02-03", &never());
    let find = |from, to| closest(&series, &wanted(from, to));
    assert_eq!(find(Some("2026-02-05"), None).unwrap(), "2026-02-10");
    assert_eq!(
        find(Some("2026-02-10"), Some("2026-02-10")).unwrap(),
        "2026-02-10"
    );
    assert_eq!(find(None, Some("2026-02-20")).unwrap(), "2026-02-17");
    assert_eq!(find(None, Some("2026-05-01")).unwrap(), "2026-03-10");
    assert_eq!(find(Some("2026-02-11"), Some("2026-02-16")), None);
    assert_eq!(find(None, Some("2026-02-02")), None);
}

#[test]
fn the_closest_occurrence_respects_exceptions() {
    let series = weekly("2026-03-03", &never());
    let exceptions = BTreeMap::from([
        (date("2026-03-10"), Exception::Cancelled),
        (
            date("2026-03-31"),
            Exception::Moved(timed("2026-03-12", "15:00", "16:00")),
        ),
    ]);
    let any_time = wanted(None, None);
    let moved = series.closest(&any_time, &exceptions).unwrap();
    assert_eq!(moved.date, date("2026-03-31"));
    assert_eq!(moved.first_day, date("2026-03-12"));
    let without_it = Wanted {
        except: vec![date("2026-03-31"), date("2026-03-17")],
        ..any_time
    };
    let regular = series.closest(&without_it, &exceptions).unwrap();
    assert_eq!(regular.date, date("2026-03-24"));
}
