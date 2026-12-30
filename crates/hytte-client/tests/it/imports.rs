use hytte_client::core::RepeatEnd;
use hytte_client::types::CalendarId;
use hytte_client::{Draft, EventRequest, Import};
use jiff::civil::{DateTime, date};

use crate::fixture::{id, zone};

const DENTIST: &str = "BEGIN:VEVENT\r\nUID:dentist\r\nDTSTART:20270112T083000Z\r\n\
    DTEND:20270112T090000Z\r\nSUMMARY:Dentist\r\nLOCATION:Main Street 1\r\n\
    DESCRIPTION:Bring your card\r\nEND:VEVENT\r\n";
const HOLIDAY: &str = "BEGIN:VEVENT\r\nUID:holiday\r\nDTSTART;VALUE=DATE:20270104\r\n\
    DTEND;VALUE=DATE:20270107\r\nSUMMARY:Holiday\r\nEND:VEVENT\r\n";
const COURSE: &str = "BEGIN:VEVENT\r\nUID:course\r\nDTSTART:20270113T170000Z\r\n\
    DURATION:PT1H\r\nRRULE:FREQ=WEEKLY;COUNT=5\r\nSUMMARY:Course\r\nEND:VEVENT\r\n";

fn file(events: &str) -> String {
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{events}END:VCALENDAR\r\n")
}

fn now() -> DateTime {
    "2026-12-30T14:20:00".parse().unwrap()
}

fn millis(moment: &str) -> i64 {
    let timestamp: jiff::Timestamp = moment.parse().unwrap();
    timestamp.as_millisecond()
}

fn drafts(import: &Import) -> Vec<Draft> {
    let events = import.events.iter();
    events
        .map(|event| Draft::imported(event, CalendarId(id(1)), &zone()))
        .collect()
}

fn requested(request: EventRequest) -> (Draft, bool) {
    let import = request.into_import(now(), &zone());
    let [draft] = drafts(&import).try_into().unwrap();
    (draft, import.is_complete)
}

#[test]
fn a_file_fills_a_draft_in_the_own_time_zone() {
    let import = Import::from_files(&[file(DENTIST)], &zone());
    let start = date(2027, 1, 12).at(9, 30, 0, 0);
    let expected = Draft {
        title: "Dentist".to_owned(),
        end: date(2027, 1, 12).at(10, 0, 0, 0),
        location: "Main Street 1".to_owned(),
        description: "Bring your card".to_owned(),
        ..Draft::new(start, false, CalendarId(id(1)))
    };
    assert_eq!(drafts(&import), [expected]);
    assert!(import.is_complete);
}

#[test]
fn events_of_all_files_come_in_the_order_of_their_start() {
    let files = [file(&format!("{COURSE}{DENTIST}")), file(HOLIDAY)];
    let import = Import::from_files(&files, &zone());
    let [holiday, dentist, course] = drafts(&import).try_into().unwrap();
    assert_eq!(dentist.title, "Dentist");
    assert!(holiday.all_day);
    assert_eq!(holiday.start.date(), date(2027, 1, 4));
    assert_eq!(holiday.end.date(), date(2027, 1, 6));
    let end = course.repeat.unwrap().end;
    assert!(matches!(end, RepeatEnd::Count { count } if count.get() == 5));
    assert!(import.is_complete);
}

#[test]
fn an_import_tells_when_something_is_missing() {
    let cancelled = COURSE.replace("SUMMARY", "EXDATE:20270120T170000Z\r\nSUMMARY");
    let unreadable = format!("{DENTIST}BEGIN:VEVENT\r\nUID:broken\r\nEND:VEVENT\r\n");
    for files in [
        vec![file(&cancelled)],
        vec![file(&unreadable)],
        vec![file(DENTIST), "no calendar".to_owned()],
    ] {
        let import = Import::from_files(&files, &zone());
        assert_eq!(drafts(&import).len(), 1, "{files:?}");
        assert!(!import.is_complete, "{files:?}");
    }
}

#[test]
fn a_file_without_events_is_empty() {
    assert!(Import::from_files(&[file("")], &zone()).events.is_empty());
    assert!(
        !Import::from_files(&[file(DENTIST)], &zone())
            .events
            .is_empty()
    );
}

#[test]
fn a_request_fills_a_draft() {
    let (draft, is_complete) = requested(EventRequest {
        title: "Dentist".to_owned(),
        start_millis: Some(millis("2027-01-12T08:30:00Z")),
        end_millis: Some(millis("2027-01-12T09:00:00Z")),
        rule: Some("FREQ=WEEKLY;COUNT=3".to_owned()),
        ..EventRequest::default()
    });
    assert_eq!(draft.title, "Dentist");
    assert_eq!(draft.start, date(2027, 1, 12).at(9, 30, 0, 0));
    assert_eq!(draft.end, date(2027, 1, 12).at(10, 0, 0, 0));
    let end = draft.repeat.unwrap().end;
    assert!(matches!(end, RepeatEnd::Count { count } if count.get() == 3));
    assert!(is_complete);
}

#[test]
fn a_request_without_times_starts_at_the_next_hour() {
    let (draft, _) = requested(EventRequest::default());
    assert_eq!(draft.start, date(2026, 12, 30).at(15, 0, 0, 0));
    assert_eq!(draft.end, date(2026, 12, 30).at(16, 0, 0, 0));
}

#[test]
fn a_requested_day_starts_at_midnight_in_utc_or_here() {
    for (start, end) in [
        ("2027-01-12T00:00:00Z", "2027-01-13T00:00:00Z"),
        ("2027-01-11T23:00:00Z", "2027-01-12T23:00:00Z"),
    ] {
        let (draft, _) = requested(EventRequest {
            all_day: true,
            start_millis: Some(millis(start)),
            end_millis: Some(millis(end)),
            ..EventRequest::default()
        });
        assert!(draft.all_day);
        assert_eq!(draft.start.date(), date(2027, 1, 12), "{start}");
        assert_eq!(draft.end.date(), date(2027, 1, 12), "{start}");
    }
}

#[test]
fn a_request_with_an_unknown_rule_keeps_the_event() {
    let (draft, is_complete) = requested(EventRequest {
        start_millis: Some(millis("2027-01-12T08:30:00Z")),
        rule: Some("FREQ=HOURLY".to_owned()),
        ..EventRequest::default()
    });
    assert_eq!(draft.start, date(2027, 1, 12).at(9, 30, 0, 0));
    assert_eq!(draft.repeat, None);
    assert!(!is_complete);
}

#[test]
fn a_request_outside_of_all_calendars_is_empty() {
    for all_day in [true, false] {
        let request = EventRequest {
            all_day,
            start_millis: Some(millis("9999-12-30T21:00:00Z")),
            ..EventRequest::default()
        };
        assert!(request.into_import(now(), &zone()).events.is_empty());
    }
}
