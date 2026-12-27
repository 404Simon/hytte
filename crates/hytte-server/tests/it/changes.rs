use std::io::{BufRead, BufReader, Read};

use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::Band;
use crate::events::{once, weekly};
use crate::server::{EMAIL, PASSWORD};

impl Band {
    pub fn changes(&self, project_path: &str, since: &Value) -> Value {
        let path = format!("{project_path}/changes?since={since}");
        self.send(Method::GET, &path, &self.owner, &Value::Null)
            .json()
            .unwrap()
    }

    pub fn listen(&self, token: &str) -> LiveConnection {
        let response = self.send(Method::GET, "/live", token, &Value::Null);
        assert_eq!(response.status(), StatusCode::OK);
        LiveConnection(BufReader::new(response))
    }
}

pub struct LiveConnection(BufReader<Response>);

impl LiveConnection {
    pub fn next(&mut self) -> Option<String> {
        self.0
            .by_ref()
            .lines()
            .map_while(Result::ok)
            .find_map(|line| {
                let data: Value = serde_json::from_str(line.strip_prefix("data: ")?).unwrap();
                Some(match data["kind"].as_str().unwrap() {
                    "project" => format!("/projects/{}", data["projectId"].as_str().unwrap()),
                    kind => kind.to_owned(),
                })
            })
    }
}

fn ids(items: &Value) -> Vec<&str> {
    let items = items.as_array().unwrap();
    items
        .iter()
        .map(|item| item["id"].as_str().or(item.as_str()).unwrap())
        .collect()
}

#[test]
fn a_new_app_gets_everything_and_then_only_changes() {
    let band = Band::new();
    let gigs = band.calendar(&band.path, "Gigs");
    let gig = band.event(&gigs, "Gig", &once("2026-12-05"));
    let rehearsal = band.event(&gigs, "Rehearsal", &weekly("2026-12-01"));

    let all = band.changes(&band.path, &json!(0));
    assert_eq!(ids(&all["calendars"]), [&gigs]);
    assert_eq!(ids(&all["events"]), [&gig.id, &rehearsal.id]);

    let nothing = band.changes(&band.path, &all["revision"]);
    let revision = &all["revision"];
    assert_eq!(
        nothing,
        json!({ "revision": revision, "calendars": [], "events": [], "removed": [] })
    );

    let eighth = format!("{}/occurrences/2026-12-08", rehearsal.path);
    band.change(&band.owner, &eighth, &json!({ "title": "Recording" }));
    let changes = band.changes(&band.path, revision);
    assert_eq!(ids(&changes["calendars"]), Vec::<&str>::new());
    assert_eq!(
        changes["events"],
        json!([{
            "id": rehearsal.id,
            "calendarId": gigs,
            "title": "Rehearsal",
            "description": "",
            "location": "",
            "schedule": weekly("2026-12-01"),
            "exceptions": [{
                "date": "2026-12-08",
                "cancelled": false,
                "changes": { "title": "Recording" }
            }],
            "audience": { "kind": "everyone" },
            "answers": [], "extras": [],
            "reminders": null, "locked": false
        }])
    );
}

#[test]
fn removed_items_are_reported_until_they_return() {
    let band = Band::new();
    let gigs = band.calendar(&band.path, "Gigs");
    let gigs_path = format!("{}/calendars/{gigs}", band.path);
    let gig = band.event(&gigs, "Gig", &once("2026-12-05"));
    let start = band.changes(&band.path, &json!(0))["revision"].clone();
    let call = |method, path: &str| {
        let response = band.send(method, path, &band.owner, &Value::Null);
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    };

    for (path, id) in [(&gig.path, &gig.id), (&gigs_path, &gigs)] {
        call(Method::DELETE, path);
        let deleted = band.changes(&band.path, &start);
        assert_eq!(ids(&deleted["removed"]), [id]);

        call(Method::POST, &format!("{path}/restore"));
        let restored = band.changes(&band.path, &deleted["revision"]);
        assert_eq!(ids(&restored["removed"]), Vec::<&str>::new());
        assert_eq!(ids(&restored["events"]), [&gig.id]);
    }
}

#[test]
fn an_event_that_moves_leaves_one_project_and_enters_the_other() {
    let band = Band::new();
    let choir = band.project("Choir");
    let gigs = band.calendar(&band.path, "Gigs");
    let concerts = band.calendar(&choir, "Concerts");
    let gig = band.event(&gigs, "Gig", &once("2026-12-05"));

    for (calendar, left, entered) in [(&concerts, &band.path, &choir), (&gigs, &choir, &band.path)]
    {
        band.change(&band.owner, &gig.path, &json!({ "calendarId": calendar }));
        let left = band.changes(left, &json!(0));
        assert_eq!(ids(&left["removed"]), [&gig.id]);
        assert_eq!(ids(&left["events"]), Vec::<&str>::new());
        let entered = band.changes(entered, &json!(0));
        assert_eq!(ids(&entered["removed"]), Vec::<&str>::new());
        assert_eq!(ids(&entered["events"]), [&gig.id]);
    }
}

#[test]
fn only_members_see_changes() {
    let band = Band::new();
    let path = format!("{}/changes", band.path);

    for (token, status) in [
        (band.member("viewer"), StatusCode::OK),
        (band.outsider(), StatusCode::NOT_FOUND),
        (band.admin.clone(), StatusCode::FORBIDDEN),
    ] {
        let response = band.send(Method::GET, &path, &token, &Value::Null);
        assert_eq!(response.status(), status);
    }
}

#[test]
fn live_connections_name_the_projects_that_changed() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let choir = band.project("Choir");
    let mut owner = band.listen(&band.owner);
    let mut viewer = band.listen(&viewer);

    band.calendar(&choir, "Concerts");
    band.calendar(&band.path, "Gigs");

    assert_eq!(owner.next().unwrap(), choir);
    assert_eq!(owner.next().unwrap(), band.path);
    assert_eq!(viewer.next().unwrap(), band.path);
}

#[test]
fn live_connections_tell_when_the_list_of_projects_changes() {
    let band = Band::new();
    let token = band.member("viewer");
    let user: Value = band.server.me(&token).json().unwrap();
    let mut viewer = band.listen(&token);
    let member_path = format!("{}/members/{}", band.path, user["id"].as_str().unwrap());

    band.change(&band.owner, &band.path, &json!({ "name": "Orchestra" }));
    assert_eq!(viewer.next().unwrap(), "projects");
    band.change(&band.owner, &member_path, &json!({ "role": "editor" }));
    assert_eq!(viewer.next().unwrap(), "projects");
    assert_eq!(viewer.next().unwrap(), band.path);
    band.send(Method::DELETE, &band.path, &band.owner, &Value::Null)
        .error_for_status()
        .unwrap();
    assert_eq!(viewer.next().unwrap(), "projects");
}

#[test]
fn members_hear_about_invites_and_each_other() {
    let band = Band::new();
    let mut owner = band.listen(&band.owner);
    let mut next_is_band = || assert_eq!(owner.next().unwrap(), band.path);

    let viewer = band.member("viewer");
    next_is_band();
    next_is_band();

    let user: Value = band.server.me(&viewer).json().unwrap();
    let member_path = format!("{}/members/{}", band.path, user["id"].as_str().unwrap());
    band.change(&band.owner, &member_path, &json!({ "role": "editor" }));
    next_is_band();
    band.send(Method::DELETE, &member_path, &viewer, &Value::Null)
        .error_for_status()
        .unwrap();
    next_is_band();
}

#[test]
fn members_hear_when_the_admin_takes_back_an_invite() {
    let band = Band::new();
    let admin = band.server.token(EMAIL, PASSWORD);
    let send = |method, path: &str, token: &str, body: &Value| {
        band.send(method, path, token, body)
            .error_for_status()
            .unwrap()
    };
    let mut owner = band.listen(&band.owner);
    let stranger = json!({ "email": "stranger@example.org", "role": "viewer" });
    let invites = format!("{}/invites", band.path);
    send(Method::POST, &invites, &band.owner, &stranger);
    assert_eq!(owner.next().unwrap(), band.path);

    let open: Value = send(Method::GET, "/invites", &admin, &Value::Null)
        .json()
        .unwrap();
    let invite = format!("/invites/{}", open[0]["id"].as_str().unwrap());
    send(Method::DELETE, &invite, &admin, &Value::Null);
    assert_eq!(owner.next().unwrap(), band.path);
}

#[test]
fn invited_people_hear_when_the_inviter_loses_the_project() {
    for (method, in_project, body) in [
        (Method::PATCH, true, json!({ "role": "editor" })),
        (Method::DELETE, true, Value::Null),
        (Method::DELETE, false, Value::Null),
    ] {
        let band = Band::new();
        let members = format!("{}/members", band.path);
        let id_of = |token: &str| {
            let user: Value = band.server.me(token).json().unwrap();
            user["id"].as_str().unwrap().to_owned()
        };
        let second = format!("{members}/{}", id_of(&band.member("editor")));
        band.change(&band.owner, &second, &json!({ "role": "owner" }));
        let outsider = band.outsider();
        let mut inbox = band.listen(&outsider);
        let invite = json!({ "email": "outsider@example.org", "role": "viewer" });
        let invites = format!("{}/invites", band.path);
        band.send(Method::POST, &invites, &band.owner, &invite)
            .error_for_status()
            .unwrap();
        assert_eq!(inbox.next().unwrap(), "inbox");

        let parent = if in_project { &members } else { "/users" };
        let owner = format!("{parent}/{}", id_of(&band.owner));
        band.send(method, &owner, &band.admin, &body)
            .error_for_status()
            .unwrap();

        assert_eq!(inbox.next().unwrap(), "inbox");
        let received: Value = band.get("/inbox", &outsider);
        assert_eq!(received["projectInvites"], json!([]));
    }
}

#[test]
fn a_live_connection_ends_with_the_session() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let mut connection = band.listen(&viewer);

    band.send(Method::POST, "/auth/logout", &viewer, &Value::Null)
        .error_for_status()
        .unwrap();
    band.calendar(&band.path, "Gigs");

    assert_eq!(connection.next(), None);
}

#[test]
fn live_connections_do_not_hold_up_a_shutdown() {
    let band = Band::new();
    let mut connection = band.listen(&band.owner);

    assert!(band.server.terminate().success());
    assert_eq!(connection.next(), None);
}
