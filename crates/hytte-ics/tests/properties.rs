#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use std::collections::BTreeMap;

use hytte_core::{Date, Moment, Range, Schedule, Shape};
use hytte_ics::{Calendar, Event, Exception};
use jiff::civil::DateTime;
use proptest::prelude::*;
use serde_json::{Value, json};

const ZONES: [&str; 5] = [
    "Europe/Berlin",
    "America/New_York",
    "Asia/Kolkata",
    "Australia/Lord_Howe",
    "Pacific/Kiritimati",
];

#[derive(Clone, Debug)]
struct Written {
    lines: String,
    schedule: Schedule,
}

fn parse(body: &str) -> Calendar {
    let text = format!("BEGIN:VCALENDAR\r\n{body}END:VCALENDAR\r\n");
    Calendar::parse(&text, &"Europe/Berlin".parse().unwrap()).unwrap()
}

fn only_event(lines: &str) -> Event {
    let calendar = parse(&format!("BEGIN:VEVENT\r\nUID:one\r\n{lines}END:VEVENT\r\n"));
    let [event] = calendar.events.try_into().unwrap();
    event
}

fn date(days: i64) -> Date {
    let start: Date = "2024-01-01".parse().unwrap();
    start + jiff::Span::new().days(days)
}

fn in_utc(moment: &Moment) -> String {
    let utc = moment.seen_from(&"UTC".parse().unwrap());
    format!("{}Z", utc.strftime("%Y%m%dT%H%M%S"))
}

fn start_on(schedule: &Schedule, date: Date) -> Option<Moment> {
    match schedule.span().starting_on(date).shape() {
        Shape::AllDay { .. } => None,
        Shape::Timed { start, .. } => Some(start.clone()),
    }
}

fn span() -> impl Strategy<Value = (String, Value)> {
    let all_day = (0..1500_i64, 1..5_i64).prop_map(|(day, length)| {
        let (start, end) = (date(day), date(day + length));
        let lines = format!(
            "DTSTART;VALUE=DATE:{}\r\nDTEND;VALUE=DATE:{}\r\n",
            start.strftime("%Y%m%d"),
            end.strftime("%Y%m%d")
        );
        (lines, json!({"kind": "allDay", "start": start, "end": end}))
    });
    let timed = (
        0..1500_i64,
        0..24_i8,
        0..60_i8,
        120..3000_i64,
        prop::sample::select(&ZONES),
    )
        .prop_map(|(day, hour, minute, length, zone)| {
            let start = date(day).at(hour, minute, 0, 0);
            let end = start + jiff::Span::new().minutes(length);
            let line = |name, local: DateTime| {
                format!("{name};TZID={zone}:{}\r\n", local.strftime("%Y%m%dT%H%M%S"))
            };
            (
                line("DTSTART", start) + &line("DTEND", end),
                json!({
                    "kind": "timed",
                    "start": {"local": start, "zone": zone},
                    "end": {"local": end, "zone": zone},
                }),
            )
        });
    prop_oneof![all_day, timed]
}

#[derive(Clone, Debug)]
enum End {
    Never,
    Count(u32),
    Until(Date),
}

fn repeating() -> impl Strategy<Value = Written> {
    let frequency = prop::sample::select(&["DAILY", "WEEKLY", "MONTHLY", "YEARLY"]);
    let end = prop_oneof![
        Just(End::Never),
        (1..40_u32).prop_map(End::Count),
        (1500..3000_i64).prop_map(|days| End::Until(date(days))),
    ];
    (span(), frequency, 1..5_u8, end).prop_map(|((lines, span), frequency, interval, end)| {
        let rule = format!("FREQ={frequency};INTERVAL={interval}");
        let json_end = match &end {
            End::Never => json!({"kind": "never"}),
            End::Count(count) => json!({"kind": "count", "count": count}),
            End::Until(date) => json!({"kind": "until", "date": date}),
        };
        let schedule: Schedule = serde_json::from_value(
            json!({"span": span, "repeat": {"rule": rule, "end": json_end}}),
        )
        .unwrap();
        let end = match end {
            End::Never => String::new(),
            End::Count(count) => format!(";COUNT={count}"),
            End::Until(date) => {
                let until = start_on(&schedule, date).map_or_else(
                    || date.strftime("%Y%m%d").to_string(),
                    |start| in_utc(&start),
                );
                format!(";UNTIL={until}")
            }
        };
        Written {
            lines: format!("{lines}RRULE:{rule}{end}\r\n"),
            schedule,
        }
    })
}

fn hostile_line() -> impl Strategy<Value = String> {
    let name = prop::sample::select(&[
        "DTSTART",
        "DTSTART;VALUE=DATE",
        "DTSTART;TZID=Pacific/Kiritimati",
        "DTSTART;TZID=Nowhere",
        "DTEND",
        "DTEND;TZID=America/New_York",
        "DURATION",
        "RRULE",
        "EXDATE",
        "RECURRENCE-ID",
        "SEQUENCE",
        "STATUS",
        "SUMMARY",
    ]);
    let moment = (
        prop_oneof![
            Just(0_u16),
            Just(1599),
            1600..=1601_u16,
            2020..2030_u16,
            2399..=2401_u16,
            Just(9999)
        ],
        0..14_u8,
        0..33_u8,
        prop::sample::select(&["", "T000000", "T235960Z", "T120000", "T993000Z"]),
    )
        .prop_map(|(year, month, day, time)| format!("{year:04}{month:02}{day:02}{time}"));
    let duration = (
        any::<u32>(),
        prop::sample::select(&["W", "D"]),
        any::<bool>(),
    )
        .prop_map(|(amount, unit, minus)| {
            format!("{}P{amount}{unit}", if minus { "-" } else { "" })
        });
    let rule = (
        prop::sample::select(&["YEARLY", "MONTHLY", "WEEKLY", "DAILY", "HOURLY", "NEVER"]),
        prop::sample::select(&[
            "",
            ";BYMONTH=2;BYMONTHDAY=30",
            ";BYDAY=-5MO",
            ";BYDAY=99MO",
            ";BYSETPOS=-366",
            ";BYWEEKNO=53",
            ";BYYEARDAY=366",
            ";BYHOUR=9,15",
        ]),
        any::<u16>(),
        prop_oneof![
            Just(String::new()),
            any::<u32>().prop_map(|count| format!(";COUNT={count}")),
            moment.clone().prop_map(|until| format!(";UNTIL={until}"))
        ],
    )
        .prop_map(|(frequency, by, interval, end)| {
            format!("FREQ={frequency}{by};INTERVAL={interval}{end}")
        });
    let value = prop_oneof![
        4 => moment,
        1 => duration,
        2 => rule,
        1 => "[ -~äß😀]{0,20}",
        1 => Just("CANCELLED".to_owned()),
    ];
    (name, value).prop_map(|(name, value)| format!("{name}:{value}\r\n"))
}

fn hostile_event() -> impl Strategy<Value = String> {
    (0..3_u8, prop::collection::vec(hostile_line(), 0..7)).prop_map(|(uid, lines)| {
        format!(
            "BEGIN:VEVENT\r\nUID:{uid}\r\n{}DTSTART:20260105T090000Z\r\nEND:VEVENT\r\n",
            lines.concat()
        )
    })
}

fn show(event: &Event) {
    let year = Range::new(date(730), date(1095), "Europe/Berlin".parse().unwrap()).unwrap();
    drop(event.schedule.occurrences(&year, &BTreeMap::new()));
}

proptest! {
    #[test]
    fn reads_the_schedule_that_was_written(Written { lines, schedule } in repeating()) {
        prop_assert_eq!(only_event(&lines).schedule, schedule);
    }

    #[test]
    fn cancels_exactly_the_excluded_date(
        Written { lines, schedule } in repeating(), index in any::<prop::sample::Index>(),
    ) {
        let from = schedule.span().first_day();
        let range = Range::new(
            from,
            from + jiff::Span::new().days(366),
            "Europe/Berlin".parse().unwrap(),
        ).unwrap();
        let occurrences = schedule.occurrences(&range, &BTreeMap::new());
        prop_assume!(!occurrences.is_empty());
        let excluded = index.get(&occurrences).date;
        let value = start_on(&schedule, excluded).map_or_else(
            || format!(";VALUE=DATE:{}", excluded.strftime("%Y%m%d")),
            |start| format!(":{}", in_utc(&start)),
        );
        let event = only_event(&format!("{lines}EXDATE{value}\r\n"));
        prop_assert_eq!(event.exceptions, BTreeMap::from([(excluded, Exception::Cancelled)]));
    }

    #[test]
    fn survives_hostile_events(events in prop::collection::vec(hostile_event(), 1..5)) {
        let calendar = parse(&events.concat());
        prop_assert!(calendar.events.len() + calendar.unreadable <= events.len());
        calendar.events.iter().for_each(show);
    }

    #[test]
    fn survives_any_text(text in "(BEGIN:|END:|VEVENT|VCALENDAR|[;:,=\"\\\\]|\r\n|\\PC){0,60}") {
        let text = format!("BEGIN:VCALENDAR\r\n{text}\r\nEND:VCALENDAR\r\n");
        if let Ok(calendar) = Calendar::parse(&text, &"Europe/Berlin".parse().unwrap()) {
            calendar.events.iter().for_each(show);
        }
    }
}
