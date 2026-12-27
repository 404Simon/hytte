use std::thread::sleep;
use std::time::Duration;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::{Band, eventually};
use crate::feed::Feed;

const LECTURE: &str = "BEGIN:VEVENT\r
UID:lecture\r
DTSTART;TZID=Europe/Berlin:20260105T090000\r
DTEND;TZID=Europe/Berlin:20260105T103000\r
RRULE:FREQ=WEEKLY;COUNT=4\r
EXDATE;TZID=Europe/Berlin:20260112T090000\r
SUMMARY:Statistics\r
DESCRIPTION:Bring paper\r
LOCATION:Room 204\r
END:VEVENT\r
BEGIN:VEVENT\r
UID:lecture\r
RECURRENCE-ID;TZID=Europe/Berlin:20260119T090000\r
DTSTART;TZID=Europe/Berlin:20260119T140000\r
DTEND;TZID=Europe/Berlin:20260119T153000\r
SUMMARY:Statistics exam\r
LOCATION:Great hall\r
END:VEVENT\r
";

const HOLIDAY: &str = "BEGIN:VEVENT\r
UID:holiday\r
DTSTART;VALUE=DATE:20260106\r
SUMMARY:Epiphany\r
TRANSP:TRANSPARENT\r
END:VEVENT\r
";

impl Band {
    fn subscribe(&self, token: &str, address: &str) -> StatusCode {
        let body = json!({
            "name": "Timetable", "color": "#3b82d6", "address": address, "zone": "Europe/Berlin"
        });
        self.send(Method::POST, "/subscriptions", token, &body)
            .status()
    }

    fn subscribed(&self, address: &str) -> String {
        assert_eq!(self.subscribe(&self.owner, address), StatusCode::NO_CONTENT);
        let subscriptions = self.subscriptions(&self.owner);
        format!(
            "/subscriptions/{}",
            subscriptions[0]["id"].as_str().unwrap()
        )
    }
}

#[test]
fn a_subscription_appears_in_the_personal_project() {
    let band = Band::new();
    let feed = Feed::open(&[LECTURE, HOLIDAY].concat());
    band.subscribed(&feed.address());

    let personal = band.personal(&band.owner);
    let subscriptions = band.subscriptions(&band.owner);
    let [subscription] = subscriptions.as_slice() else {
        panic!("{subscriptions:?}")
    };
    assert_eq!(
        subscription["source"],
        json!({ "kind": "address", "address": feed.address() })
    );
    assert_eq!(subscription["failed"], false);
    assert_eq!(
        subscription["links"],
        json!([{ "projectId": personal.replace("/projects/", ""), "access": "details" }])
    );

    let changes = band.copy_of(&personal, &band.owner);
    assert_eq!(changes["calendars"][0]["name"], "Timetable");
    assert_eq!(
        changes["calendars"][0]["subscription"],
        json!({ "id": subscription["id"], "access": "details" })
    );
    assert_eq!(
        band.titles(&personal, &band.owner),
        ["Epiphany", "Statistics"]
    );
    let occurrences: Vec<Value> = band.get(
        "/occurrences?from=2026-01-01&to=2026-02-01&zone=Europe/Berlin",
        &band.owner,
    );
    let shown: Vec<_> = occurrences
        .iter()
        .filter(|occurrence| occurrence["title"] != "Epiphany")
        .map(|occurrence| {
            (
                occurrence["title"].as_str().unwrap(),
                occurrence["location"].as_str().unwrap(),
                occurrence["span"]["start"]["local"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("Statistics", "Room 204", "2026-01-05T09:00:00"),
            ("Statistics", "Room 204", "2026-01-26T09:00:00"),
            ("Statistics exam", "Great hall", "2026-01-19T14:00:00"),
        ]
    );
}

#[test]
fn busy_links_show_only_when_someone_is_busy() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let feed = Feed::open(&[LECTURE, HOLIDAY].concat());
    let subscription = band.subscribed(&feed.address());

    assert_eq!(
        band.link(&band.owner, &subscription, "busy"),
        StatusCode::NO_CONTENT
    );
    let changes = band.copy_of(&band.path, &viewer);
    let events = changes["events"].as_array().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0]["schedule"]["span"]["start"]["local"],
        "2026-01-05T09:00:00"
    );
    for secret in [
        "Statistics",
        "Bring paper",
        "Room 204",
        "Great hall",
        "127.0.0.1",
    ] {
        assert!(!changes.to_string().contains(secret), "{secret}");
    }

    assert_eq!(
        band.link(&band.owner, &subscription, "details"),
        StatusCode::NO_CONTENT
    );
    assert_eq!(band.titles(&band.path, &viewer), ["Epiphany", "Statistics"]);
    assert_eq!(
        band.link(&band.owner, &subscription, "busy"),
        StatusCode::NO_CONTENT
    );
    assert_eq!(band.titles(&band.path, &viewer), [""]);
}

#[test]
fn private_events_of_a_subscription_stay_hidden_from_members() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let feed = Feed::open(&LECTURE.replace(
        "SUMMARY:Statistics exam",
        "CLASS:PRIVATE\r\nSUMMARY:Surgery",
    ));
    let subscription = band.subscribed(&feed.address());

    let linked = band.link(&band.owner, &subscription, "details");

    assert_eq!(linked, StatusCode::NO_CONTENT);
    assert_eq!(band.titles(&band.path, &viewer), [""]);
    let copy = band.copy_of(&band.path, &viewer).to_string();
    assert!(!copy.contains("Surgery"), "{copy}");
    let own = band.copy_of(&band.personal(&band.owner), &band.owner);
    assert!(own.to_string().contains("Surgery"));
}

#[test]
fn nobody_edits_a_subscribed_calendar() {
    let band = Band::new();
    let feed = Feed::open(LECTURE);
    let subscription = band.subscribed(&feed.address());
    band.link(&band.owner, &subscription, "details");
    let changes = band.copy_of(&band.path, &band.owner);
    let calendar = changes["calendars"][0]["id"].as_str().unwrap();
    let event = changes["events"][0]["id"].as_str().unwrap();
    let schedule = &changes["events"][0]["schedule"];

    let title = json!({ "title": "Party" });
    let new_event = json!({
        "id": "0190b5a0-0000-7000-8000-000000000000", "calendarId": calendar,
        "title": "Party", "schedule": schedule
    });
    for (method, path, body) in [
        (Method::POST, "/events".to_owned(), &new_event),
        (Method::PATCH, format!("/events/{event}"), &title),
        (Method::DELETE, format!("/events/{event}"), &Value::Null),
        (
            Method::PATCH,
            format!("/events/{event}/occurrences/2026-01-05"),
            &title,
        ),
        (
            Method::DELETE,
            format!("/events/{event}/occurrences/2026-01-05"),
            &Value::Null,
        ),
    ] {
        let status = band.send(method.clone(), &path, &band.owner, body).status();
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path}");
    }
    let reminders = band.send(
        Method::PUT,
        &format!("/events/{event}/reminders"),
        &band.owner,
        &json!([10]),
    );
    assert_eq!(reminders.status(), StatusCode::NO_CONTENT);
    let trash: Value = band.get(&format!("{}/trash", band.path), &band.owner);
    assert_eq!(trash["occurrences"], json!([]));
}

#[test]
fn a_refresh_changes_only_what_differs() {
    let mut band = Band::new();
    let feed = Feed::open(&[LECTURE, HOLIDAY].concat());
    band.subscribed(&feed.address());
    let personal = band.personal(&band.owner);
    let before = band.copy_of(&personal, &band.owner);
    let id_of = |changes: &Value, title: &str| {
        let events = changes["events"].as_array().unwrap();
        let event = events.iter().find(|event| event["title"] == title);
        event.map(|event| event["id"].clone())
    };

    let dinner = LECTURE
        .replace("UID:lecture", "UID:dinner")
        .replace("Statistics", "Dinner");
    let moved = LECTURE.replace("Room 204", "Room 7");
    feed.set(&format!("{dinner}{moved}"));
    band.restart();
    eventually(|| band.titles(&personal, &band.owner) == ["Dinner", "Statistics"]);
    let path = format!("{personal}/changes?since={}", before["revision"]);
    let after: Value = band.get(&path, &band.owner);
    assert_eq!(id_of(&after, "Statistics"), id_of(&before, "Statistics"));
    assert_eq!(after["removed"], json!([id_of(&before, "Epiphany")]));

    let stamped = moved.replace("SUMMARY", "DTSTAMP:20260101T000000Z\r\nSUMMARY");
    feed.set(&format!("{dinner}{stamped}"));
    let requests = feed.requests();
    band.restart();
    eventually(|| feed.requests() > requests);
    sleep(Duration::from_millis(200));
    let path = format!("{personal}/changes?since={}", after["revision"]);
    let unchanged: Value = band.get(&path, &band.owner);
    assert_eq!(unchanged["events"], json!([]));
    assert_eq!(unchanged["removed"], json!([]));
}

#[test]
fn a_failed_refresh_keeps_the_events() {
    let mut band = Band::new();
    let feed = Feed::open(LECTURE);
    band.subscribed(&feed.address());
    let personal = band.personal(&band.owner);
    for (status, body) in [
        ("500 Internal Server Error", ""),
        ("200 OK", "<title>Log in</title>"),
        ("200 OK", "BEGIN:VCALENDAR\r\n"),
    ] {
        feed.answer_with(status, body);
        band.restart();
        eventually(|| band.subscriptions(&band.owner)[0]["failed"] == true);
        assert_eq!(band.titles(&personal, &band.owner), ["Statistics"]);

        feed.set(LECTURE);
        band.restart();
        eventually(|| band.subscriptions(&band.owner)[0]["failed"] == false);
    }
}

#[test]
fn bad_addresses_are_refused() {
    let band = Band::new();
    let feed = Feed::open(LECTURE);
    for address in [
        "",
        "timetable",
        "file:///etc/passwd",
        "ftp://example.org/a.ics",
    ] {
        let status = band.subscribe(&band.owner, address);
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{address}");
    }
    feed.answer_with("200 OK", "<title>Log in</title>");
    assert_eq!(
        band.subscribe(&band.owner, &feed.address()),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    feed.answer_with("404 Not Found", "");
    assert_eq!(
        band.subscribe(&band.owner, &feed.address()),
        StatusCode::BAD_GATEWAY
    );
    feed.answer_with("200 OK", &"x".repeat(6 * 1024 * 1024));
    assert_eq!(
        band.subscribe(&band.owner, &feed.address()),
        StatusCode::BAD_GATEWAY
    );
    assert_eq!(band.subscriptions(&band.owner), Vec::<Value>::new());
}

#[test]
fn private_networks_are_never_contacted() {
    let band = Band::new();
    let secret = Feed::open(LECTURE);
    let feed = Feed::open("");
    feed.redirect_to(&secret.address_on("127.0.0.2"));
    for address in [secret.address_on("127.0.0.2"), feed.address()] {
        assert_eq!(
            band.subscribe(&band.owner, &address),
            StatusCode::BAD_GATEWAY
        );
    }
    assert_eq!(secret.requests(), 0);
    feed.redirect_to(&secret.address());
    assert_eq!(
        band.subscribe(&band.owner, &feed.address()),
        StatusCode::NO_CONTENT
    );
    assert_eq!(secret.requests(), 1);
}

#[test]
fn only_its_owner_manages_a_subscription() {
    let band = Band::new();
    let editor = band.member("editor");
    let feed = Feed::open(LECTURE);
    let subscription = band.subscribed(&feed.address());
    assert_eq!(band.subscriptions(&editor), Vec::<Value>::new());
    assert_eq!(
        band.link(&editor, &subscription, "details"),
        StatusCode::NOT_FOUND
    );
    for method in [Method::PUT, Method::DELETE] {
        let body = match method {
            Method::PUT => json!({ "name": "Mine", "color": "#3b82d6" }),
            _ => Value::Null,
        };
        let status = band.send(method, &subscription, &editor, &body).status();
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    let viewer = band.member("viewer");
    assert_eq!(
        band.subscribe(&viewer, &feed.address()),
        StatusCode::NO_CONTENT
    );
    let id = band.subscriptions(&viewer)[0]["id"].clone();
    let own = format!("/subscriptions/{}", id.as_str().unwrap());
    assert_eq!(band.link(&viewer, &own, "busy"), StatusCode::FORBIDDEN);
}

#[test]
fn a_new_name_reaches_every_project() {
    let band = Band::new();
    let feed = Feed::open(LECTURE);
    let subscription = band.subscribed(&feed.address());
    band.link(&band.owner, &subscription, "busy");
    let body = json!({ "name": "University", "color": "#d9483b" });
    let renamed = band.send(Method::PUT, &subscription, &band.owner, &body);
    assert_eq!(renamed.status(), StatusCode::NO_CONTENT);
    for project in [&band.path, &band.personal(&band.owner)] {
        let calendar = &band.copy_of(project, &band.owner)["calendars"][0];
        assert_eq!(calendar["name"], "University");
        assert_eq!(calendar["color"], "#d9483b");
    }
}

#[test]
fn a_calendar_goes_when_its_link_member_or_subscription_goes() {
    let band = Band::new();
    let editor = band.member("editor");
    let feed = Feed::open(LECTURE);
    let user: Value = band.server.me(&editor).json().unwrap();
    let leave = format!("{}/members/{}", band.path, user["id"].as_str().unwrap());

    band.subscribe(&editor, &feed.address());
    let id = band.subscriptions(&editor)[0]["id"].clone();
    let subscription = format!("/subscriptions/{}", id.as_str().unwrap());
    let unlink = format!("{subscription}{}", band.path);
    for (path, token) in [
        (&unlink, &editor),
        (&subscription, &editor),
        (&leave, &band.owner),
    ] {
        if band.subscriptions(&editor).is_empty() {
            band.subscribe(&editor, &feed.address());
        }
        let id = band.subscriptions(&editor)[0]["id"].clone();
        let current = format!("/subscriptions/{}", id.as_str().unwrap());
        assert_eq!(
            band.link(&editor, &current, "details"),
            StatusCode::NO_CONTENT
        );
        let before = band.copy_of(&band.path, &band.owner);
        let calendar = before["calendars"][0]["id"].clone();
        let removed = band.send(Method::DELETE, path, token, &Value::Null);
        assert_eq!(removed.status(), StatusCode::NO_CONTENT, "{path}");
        let path = format!("{}/changes?since={}", band.path, before["revision"]);
        let after: Value = band.get(&path, &band.owner);
        assert_eq!(after["removed"], json!([calendar]));
        assert_eq!(band.titles(&band.path, &band.owner), Vec::<String>::new());
    }
}

#[test]
fn an_editor_removes_a_subscribed_calendar_from_a_project() {
    let band = Band::new();
    let editor = band.member("editor");
    let feed = Feed::open(LECTURE);
    let subscription = band.subscribed(&feed.address());
    band.link(&band.owner, &subscription, "details");
    let before = band.copy_of(&band.path, &editor);
    let calendar = &before["calendars"][0]["id"];
    let path = format!("{}/calendars/{}", band.path, calendar.as_str().unwrap());

    let removed = band.send(Method::DELETE, &path, &editor, &Value::Null);
    assert_eq!(removed.status(), StatusCode::NO_CONTENT);
    let changes = format!("{}/changes?since={}", band.path, before["revision"]);
    let after: Value = band.get(&changes, &editor);
    assert_eq!(after["removed"], json!([calendar]));
    let trash: Value = band.get(&format!("{}/trash", band.path), &editor);
    assert_eq!(trash["calendars"], json!([]));
    let personal = band.personal(&band.owner);
    assert_eq!(band.titles(&personal, &band.owner), ["Statistics"]);

    assert_eq!(
        band.link(&band.owner, &subscription, "busy"),
        StatusCode::NO_CONTENT
    );
    assert_eq!(band.titles(&band.path, &editor), [""]);
}

#[test]
fn a_subscribed_calendar_stays_in_the_personal_project() {
    let band = Band::new();
    let feed = Feed::open(LECTURE);
    let subscription = band.subscribed(&feed.address());
    let personal = band.personal(&band.owner);
    let calendar = band.copy_of(&personal, &band.owner)["calendars"][0]["id"].clone();
    let path = format!("{personal}/calendars/{}", calendar.as_str().unwrap());

    let refused = band.send(Method::DELETE, &path, &band.owner, &Value::Null);
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
    assert_eq!(band.titles(&personal, &band.owner), ["Statistics"]);

    let unlink = format!("{subscription}{personal}");
    let hidden = band.send(Method::DELETE, &unlink, &band.owner, &Value::Null);
    assert_eq!(hidden.status(), StatusCode::NO_CONTENT);
    assert_eq!(band.titles(&personal, &band.owner), Vec::<String>::new());
}
