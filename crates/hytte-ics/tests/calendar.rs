#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use std::collections::BTreeMap;

use hytte_core::{Date, Range, Shape, Span};
use hytte_ics::{Calendar, Event, Exception};

const BERLIN: &str = "Europe/Berlin";

fn parse(body: &str) -> Calendar {
    let text = format!(
        "BEGIN:VCALENDAR\nVERSION:2.0\n{}\nEND:VCALENDAR\n",
        body.trim()
    );
    Calendar::parse(&text.replace('\n', "\r\n"), &BERLIN.parse().unwrap()).unwrap()
}

fn event(lines: &str) -> Event {
    let calendar = parse(&format!(
        "BEGIN:VEVENT\nUID:lecture\n{}\nEND:VEVENT",
        lines.trim()
    ));
    assert_eq!(calendar.unreadable, 0, "{lines}");
    let [event] = calendar.events.try_into().unwrap();
    event
}

fn date(value: &str) -> Date {
    value.parse().unwrap()
}

fn shown(span: &Span) -> String {
    match span.shape() {
        Shape::AllDay { start, end } => format!("{start} to {end}"),
        Shape::Timed { start, end } => format!(
            "{} {} to {} {}",
            start.local,
            String::from(start.zone.clone()),
            end.local,
            String::from(end.zone.clone())
        ),
    }
}

fn dates(event: &Event) -> Vec<String> {
    let year = Range::new(
        date("2026-01-01"),
        date("2027-01-01"),
        BERLIN.parse().unwrap(),
    )
    .unwrap();
    let exceptions: BTreeMap<_, _> = event
        .exceptions
        .iter()
        .map(|(date, exception)| {
            let exception = match exception {
                Exception::Cancelled => hytte_core::Exception::Cancelled,
                Exception::Changed { span, .. } => hytte_core::Exception::Moved(span.clone()),
            };
            (*date, exception)
        })
        .collect();
    event
        .schedule
        .occurrences(&year, &exceptions)
        .iter()
        .map(|occurrence| occurrence.date.to_string())
        .collect()
}

#[test]
fn reads_the_name_and_texts() {
    let calendar = parse(
        r"X-WR-CALNAME:Timetable
BEGIN:VEVENT
UID:lecture
DTSTART:20260105T090000Z
SUMMARY:Statistics\, part 1
DESCRIPTION:Bring paper\nand a
  pen
LOCATION:Room 204\; first floor
END:VEVENT",
    );
    assert_eq!(calendar.name.as_deref(), Some("Timetable"));
    let details = &calendar.events.first().unwrap().details;
    assert_eq!(details.title, "Statistics, part 1");
    assert_eq!(details.description, "Bring paper\nand a pen");
    assert_eq!(details.location, "Room 204; first floor");
}

#[test]
fn reads_when_an_event_takes_place() {
    for (lines, expected) in [
        (
            "DTSTART;TZID=Europe/Berlin:20260105T090000\nDTEND;TZID=Europe/Berlin:20260105T103000",
            "2026-01-05T09:00:00 Europe/Berlin to 2026-01-05T10:30:00 Europe/Berlin",
        ),
        (
            "DTSTART;TZID=W. Europe Standard Time:20260105T090000\nDURATION:PT1H30M",
            "2026-01-05T09:00:00 Europe/Berlin to 2026-01-05T10:30:00 Europe/Berlin",
        ),
        (
            "DTSTART:20260105T090000",
            "2026-01-05T09:00:00 Europe/Berlin to 2026-01-05T09:00:00 Europe/Berlin",
        ),
        (
            "DTSTART;TZID=Europe/Berlin:20260328T120000\nDURATION:P1D",
            "2026-03-28T12:00:00 Europe/Berlin to 2026-03-29T12:00:00 Europe/Berlin",
        ),
        (
            "DTSTART;TZID=Europe/Berlin:20260328T120000\nDURATION:PT24H",
            "2026-03-28T12:00:00 Europe/Berlin to 2026-03-29T13:00:00 Europe/Berlin",
        ),
        (
            "DTSTART;VALUE=DATE:20260105\nDTEND;VALUE=DATE:20260107",
            "2026-01-05 to 2026-01-07",
        ),
        ("DTSTART;VALUE=DATE:20260105", "2026-01-05 to 2026-01-06"),
        (
            "DTSTART;VALUE=DATE:20260105\nDTEND;VALUE=DATE:20260105",
            "2026-01-05 to 2026-01-06",
        ),
        (
            "DTSTART;VALUE=DATE:20260105\nDURATION:P1W",
            "2026-01-05 to 2026-01-12",
        ),
    ] {
        assert_eq!(shown(event(lines).schedule.span()), expected, "{lines}");
    }
    let utc = event("DTSTART:20260105T090000Z\nDTEND:20260105T100000Z");
    let Shape::Timed { start, .. } = utc.schedule.span().shape() else {
        unreachable!("the event has a time")
    };
    assert_eq!(start.timestamp().to_string(), "2026-01-05T09:00:00Z");
}

#[test]
fn reads_repetitions() {
    let start = "DTSTART;TZID=Europe/Berlin:20260105T090000";
    for (rule, expected) in [
        (
            "RRULE:FREQ=WEEKLY;COUNT=2",
            vec!["2026-01-05", "2026-01-12"],
        ),
        (
            "RRULE:FREQ=WEEKLY;UNTIL=20260112T080000Z",
            vec!["2026-01-05", "2026-01-12"],
        ),
        (
            "RRULE:FREQ=WEEKLY;UNTIL=20260112T075959Z",
            vec!["2026-01-05"],
        ),
        (
            "RRULE:FREQ=WEEKLY;UNTIL=20260112",
            vec!["2026-01-05", "2026-01-12"],
        ),
        (
            "RRULE:FREQ=YEARLY;UNTIL=99991231T235959Z",
            vec!["2026-01-05"],
        ),
        (
            "RRULE:FREQ=WEEKLY;COUNT=2;BYDAY=MO;BYHOUR=9;BYMINUTE=0;BYSECOND=0",
            vec!["2026-01-05", "2026-01-12"],
        ),
        (
            "RRULE:FREQ=WEEKLY;COUNT=2;BYDAY=WE",
            vec!["2026-01-07", "2026-01-14"],
        ),
        (
            "RRULE:FREQ=WEEKLY;COUNT=4\nEXDATE:20260112T080000Z\nEXDATE;TZID=Europe/Berlin:20260119T090000",
            vec!["2026-01-05", "2026-01-26"],
        ),
    ] {
        let event = event(&format!("{start}\n{rule}"));
        assert_eq!(dates(&event), expected, "{rule}");
    }
}

const WEEKLY: &str = "BEGIN:VEVENT
UID:lecture
DTSTART;TZID=Europe/Berlin:20260105T003000
DTEND;TZID=Europe/Berlin:20260105T013000
RRULE:FREQ=WEEKLY;COUNT=3
SUMMARY:Lecture
END:VEVENT";

#[test]
fn attaches_changed_occurrences_to_their_series() {
    let calendar = parse(&format!(
        "BEGIN:VEVENT
UID:lecture
RECURRENCE-ID:20260111T233000Z
DTSTART;TZID=Europe/Berlin:20260113T100000
SUMMARY:Moved lecture
END:VEVENT
BEGIN:VEVENT
UID:lecture
RECURRENCE-ID;TZID=Europe/Berlin:20260119T003000
DTSTART;TZID=Europe/Berlin:20260119T003000
STATUS:CANCELLED
END:VEVENT
{WEEKLY}"
    ));
    let [event] = calendar.events.try_into().unwrap();
    assert_eq!(event.details.title, "Lecture");
    assert_eq!(event.exceptions.len(), 2);
    let Some(Exception::Changed { details, span }) = event.exceptions.get(&date("2026-01-12"))
    else {
        unreachable!("the occurrence was moved")
    };
    assert_eq!(details.title, "Moved lecture");
    assert_eq!(span.first_day(), date("2026-01-13"));
    assert_eq!(
        event.exceptions.get(&date("2026-01-19")),
        Some(&Exception::Cancelled)
    );
}

#[test]
fn keeps_an_occurrence_without_its_series() {
    let calendar = parse(
        "BEGIN:VEVENT
UID:lecture
RECURRENCE-ID;TZID=Europe/Berlin:20260112T090000
DTSTART;TZID=Europe/Berlin:20260113T100000
END:VEVENT",
    );
    let [event] = calendar.events.try_into().unwrap();
    assert_eq!(event.key.occurrence, Some(date("2026-01-12")));
    assert_eq!(dates(&event), ["2026-01-13"]);
}

#[test]
fn takes_the_newest_version_of_an_event() {
    let version = |sequence, title| {
        format!(
            "BEGIN:VEVENT\nUID:lecture\nDTSTART:20260105T090000Z\nSEQUENCE:{sequence}\nSUMMARY:{title}\nEND:VEVENT\n"
        )
    };
    let calendar = parse(&(version(2, "New") + &version(1, "Old")));
    let [event] = calendar.events.try_into().unwrap();
    assert_eq!(event.details.title, "New");
}

#[test]
fn tells_busy_events_from_free_ones() {
    let start = "DTSTART:20260105T090000Z";
    assert!(event(start).busy);
    assert!(event(&format!("{start}\nTRANSP:OPAQUE")).busy);
    assert!(!event(&format!("{start}\nTRANSP:TRANSPARENT")).busy);
}

#[test]
fn reads_events_without_an_id() {
    let first = "BEGIN:VEVENT\nDTSTART:20260105T090000Z\nSUMMARY:Dentist\nEND:VEVENT\n";
    let second = first.replace("0105", "0106");
    let calendar = parse(&format!("{first}{second}"));
    assert_eq!(calendar.events.len(), 2);
    assert_eq!(calendar.unreadable, 0);
    assert_eq!(parse(&format!("{second}{first}")), calendar);
}

#[test]
fn leaves_out_cancelled_events() {
    let calendar = parse(&WEEKLY.replace("SUMMARY:Lecture", "STATUS:CANCELLED"));
    assert_eq!(calendar.events, []);
    assert_eq!(calendar.unreadable, 0);
}

#[test]
fn counts_events_it_cannot_read_and_keeps_the_rest() {
    for lines in [
        "SUMMARY:No start",
        "DTSTART:99990105T090000Z",
        "DTSTART:20260105T090000Z\nDTEND:20260105T080000Z",
        "DTSTART:20260105T090000Z\nDURATION:P4294967295W",
        "DTSTART:20260105T235959Z\nDURATION:P2912438D",
        "DTSTART:20260105T090000Z\nRRULE:FREQ=HOURLY",
        "DTSTART:20260105T090000Z\nRRULE:FREQ=DAILY;BYHOUR=9,15",
        "DTSTART:20260105T090000Z\nRRULE:FREQ=DAILY;UNTIL=20250101T000000Z",
    ] {
        let calendar = parse(&format!(
            "BEGIN:VEVENT\nUID:broken\n{lines}\nEND:VEVENT\n{WEEKLY}"
        ));
        assert_eq!(calendar.unreadable, 1, "{lines}");
        assert_eq!(calendar.events.len(), 1, "{lines}");
    }
}

#[test]
fn reads_five_thousand_series_and_any_number_of_single_events() {
    let events: String = (0..5001)
        .map(|index| {
            let event =
                format!("BEGIN:VEVENT\nUID:{index}\nDTSTART:20260105T090000Z\nEND:VEVENT\n");
            let series = event
                .replace("UID:", "UID:series")
                .replace("END:", "RRULE:FREQ=DAILY\nEND:");
            event + &series
        })
        .collect();
    let calendar = parse(&events);
    assert_eq!(calendar.events.len(), 10_001);
    assert_eq!(calendar.unreadable, 1);
}

#[test]
fn rejects_what_is_not_a_complete_calendar() {
    let zone = BERLIN.parse().unwrap();
    for text in [
        "",
        "<!doctype html><title>Log in</title>",
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:lecture\r\n",
    ] {
        assert!(Calendar::parse(text, &zone).is_err(), "{text}");
    }
    assert!(Calendar::parse("\u{feff}BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n", &zone).is_ok());
}
