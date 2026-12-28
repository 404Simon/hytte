use hytte_client::LocalCopy;
use hytte_client::types::{CalendarId, Sidebar};

use crate::fixture::{calendar, copy, id, personal, shared};

const PROJECT: u128 = 200;

fn choir() -> LocalCopy {
    let calendars = vec![
        calendar(1, "Concerts"),
        calendar(2, "Rehearsals"),
        calendar(3, "Trips"),
    ];
    copy(vec![
        personal(vec![calendar(4, "Work")], Vec::new()),
        shared("Choir", calendars, Vec::new()),
    ])
}

fn moved(copy: &LocalCopy, calendar: u128, position: usize) -> LocalCopy {
    let project = id(PROJECT).into();
    LocalCopy {
        sidebar: copy.with_calendar_at(project, id(calendar).into(), position),
        ..copy.clone()
    }
}

fn names(copy: &LocalCopy) -> Vec<String> {
    let projects = copy.listed_projects();
    let choir = projects.iter().find(|project| !project.is_personal());
    let calendars = choir.unwrap().calendars.iter();
    calendars
        .map(|calendar| calendar.name.to_string())
        .collect()
}

#[test]
fn a_calendar_moves_in_both_directions() {
    let down = moved(&choir(), 1, 1);
    assert_eq!(names(&down), ["Rehearsals", "Concerts", "Trips"]);
    let up = moved(&down, 3, 0);
    assert_eq!(names(&up), ["Trips", "Rehearsals", "Concerts"]);
}

#[test]
fn a_calendar_moved_too_far_becomes_the_last() {
    assert_eq!(
        names(&moved(&choir(), 1, 9)),
        ["Rehearsals", "Trips", "Concerts"]
    );
}

#[test]
fn calendars_that_are_not_listed_keep_their_order() {
    let [work, trips]: [CalendarId; 2] = [id(4).into(), id(3).into()];
    let copy = LocalCopy {
        sidebar: Sidebar {
            calendar_order: vec![trips, work],
            hidden_calendars: vec![trips],
            ..Sidebar::default()
        },
        ..choir()
    };
    let moved = moved(&copy, 2, 0).sidebar.calendar_order;
    assert_eq!(moved, [id(2).into(), id(1).into(), trips, work]);
}

#[test]
fn a_project_moves_before_the_personal_one() {
    let copy = choir();
    let moved = copy.with_project_at(id(PROJECT).into(), 0).project_order;
    assert_eq!(moved, [id(PROJECT).into(), id(100).into()]);
}
