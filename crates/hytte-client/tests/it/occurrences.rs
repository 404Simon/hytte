use hytte_client::DevicePreferences;
use hytte_client::types::{CalendarId, Sidebar};
use serde_json::json;

use crate::fixture::{
    all_day, at, calendar, copy, event, id, march, personal, shared, subscribed, titles, weekly,
    with,
};

const MORNING: (&str, &str) = ("2026-03-02T10:00:00", "2026-03-02T11:00:00");

#[test]
fn a_calendar_in_two_projects_shows_once_with_the_most_details() {
    let lecture = at(MORNING.0, MORNING.1);
    let copy = copy(vec![
        shared(
            "Band",
            vec![subscribed(10, 1, "busy")],
            vec![event(20, 10, "", &lecture)],
        ),
        personal(
            vec![subscribed(11, 1, "edit")],
            vec![event(21, 11, "Lecture", &lecture)],
        ),
    ]);

    assert_eq!(
        titles(&march(&copy, &DevicePreferences::default())),
        ["Lecture"]
    );

    let mut preferences = DevicePreferences::default();
    preferences.show([CalendarId(id(11))], false);
    assert_eq!(titles(&march(&copy, &preferences)), [""]);
}

#[test]
fn hidden_projects_and_calendars_show_nothing() {
    let schedule = at(MORNING.0, MORNING.1);
    let projects = vec![
        shared(
            "Band",
            vec![calendar(10, "Gigs")],
            vec![event(20, 10, "Gig", &schedule)],
        ),
        personal(
            vec![calendar(11, "Private"), calendar(12, "Work")],
            vec![
                event(21, 11, "Dentist", &schedule),
                event(22, 12, "Meeting", &schedule),
            ],
        ),
    ];
    let mut copy = copy(projects);
    copy.sidebar = Sidebar {
        hidden_projects: vec![copy.projects[0].id()],
        hidden_calendars: vec![CalendarId(id(12))],
        ..Sidebar::default()
    };

    assert_eq!(
        titles(&march(&copy, &DevicePreferences::default())),
        ["Dentist"]
    );
}

#[test]
fn all_day_events_come_first_and_the_others_by_time() {
    let copy = copy(vec![personal(
        vec![calendar(10, "Private")],
        vec![
            event(
                20,
                10,
                "Late",
                &at("2026-03-02T20:00:00", "2026-03-02T21:00:00"),
            ),
            event(
                21,
                10,
                "Early",
                &at("2026-03-02T08:00:00", "2026-03-02T09:00:00"),
            ),
            event(22, 10, "Holiday", &all_day("2026-03-05", "2026-03-06")),
        ],
    )]);

    let occurrences = march(&copy, &DevicePreferences::default());

    assert_eq!(titles(&occurrences), ["Holiday", "Early", "Late"]);
}

#[test]
fn a_changed_date_has_its_own_words_and_a_cancelled_one_is_gone() {
    let exceptions = json!([
        { "date": "2026-03-09", "cancelled": false, "changes": { "title": "Concert" } },
        { "date": "2026-03-16", "cancelled": true, "changes": {} },
    ]);
    let rehearsal = event(20, 10, "Rehearsal", &weekly(MORNING.0, MORNING.1));
    let copy = copy(vec![personal(
        vec![calendar(10, "Private")],
        vec![with(rehearsal, "exceptions", exceptions)],
    )]);

    assert_eq!(
        titles(&march(&copy, &DevicePreferences::default())),
        ["Rehearsal", "Concert", "Rehearsal", "Rehearsal"]
    );
}

#[test]
fn showing_one_calendar_alone_can_be_undone() {
    let copy = copy(vec![personal(
        vec![
            calendar(10, "Private"),
            calendar(11, "Work"),
            calendar(12, "Sport"),
        ],
        vec![],
    )]);
    let [private, work, sport] = [10, 11, 12].map(|number| CalendarId(id(number)));
    let mut preferences = DevicePreferences::default();

    preferences.toggle_only(&copy, work);
    assert_eq!(
        [private, work, sport].map(|calendar| preferences.shows(calendar)),
        [false, true, false]
    );

    preferences.toggle_only(&copy, work);
    assert_eq!(preferences, DevicePreferences::default());
}
