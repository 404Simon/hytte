use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::Band;
use crate::events::{Event, once, weekly};

impl Band {
    pub fn user_id(&self, token: &str) -> Value {
        let user: Value = self.server.me(token).json().unwrap();
        user["id"].clone()
    }

    pub fn synced(&self, event: &Event) -> Value {
        let changes = self.changes(&self.path, &json!(0));
        let events = changes["events"].as_array().unwrap();
        events
            .iter()
            .find(|synced| synced["id"] == *event.id)
            .unwrap()
            .clone()
    }

    pub fn answer(&self, token: &str, path: &str, answer: &str) -> StatusCode {
        let path = format!("{path}/answer");
        self.send(Method::PUT, &path, token, &json!({ "answer": answer }))
            .status()
    }

    pub fn choose(&self, event: &Event, members: &[&Value]) -> StatusCode {
        let changes = json!({ "audience": chosen(members) });
        self.change(&self.owner, &event.path, &changes)
    }
}

pub fn chosen(members: &[&Value]) -> Value {
    json!({ "kind": "chosen", "members": members })
}

fn given(user_id: &Value, date: Option<&str>, answer: &str) -> Value {
    json!({ "userId": user_id, "date": date, "answer": answer })
}

#[test]
fn everyone_answers_unless_participants_are_chosen() {
    let band = Band::new();
    let (viewer, editor) = (band.member("viewer"), band.member("editor"));
    let viewer_id = band.user_id(&viewer);
    let calendar = band.calendar(&band.path, "Gigs");
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));

    for token in [&viewer, &editor] {
        assert_eq!(
            band.answer(token, &gig.path, "maybe"),
            StatusCode::NO_CONTENT
        );
    }
    assert_eq!(
        band.answer(&viewer, &gig.path, "yes"),
        StatusCode::NO_CONTENT
    );
    let answers = band.synced(&gig)["answers"].clone();
    assert_eq!(answers.as_array().unwrap().len(), 2);

    assert_eq!(band.choose(&gig, &[&viewer_id]), StatusCode::NO_CONTENT);
    let synced = band.synced(&gig);
    assert_eq!(synced["audience"], chosen(&[&viewer_id]));
    assert_eq!(synced["answers"], json!([given(&viewer_id, None, "yes")]));
    assert_eq!(
        band.answer(&editor, &gig.path, "yes"),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        band.answer(&band.outsider(), &gig.path, "yes"),
        StatusCode::NOT_FOUND
    );

    let everyone = json!({ "audience": { "kind": "everyone" } });
    band.change(&band.owner, &gig.path, &everyone);
    assert_eq!(
        band.answer(&editor, &gig.path, "no"),
        StatusCode::NO_CONTENT
    );
}

#[test]
fn an_answer_can_be_for_one_occurrence_and_be_withdrawn() {
    let band = Band::new();
    let owner_id = band.user_id(&band.owner);
    let calendar = band.calendar(&band.path, "Rehearsals");
    let rehearsal = band.event(&calendar, "Rehearsal", &weekly("2026-12-01"));
    let on = |date: &str| format!("{}/occurrences/{date}", rehearsal.path);

    band.answer(&band.owner, &rehearsal.path, "yes");
    assert_eq!(
        band.answer(&band.owner, &on("2026-12-08"), "no"),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        band.answer(&band.owner, &on("2026-12-09"), "no"),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        band.synced(&rehearsal)["answers"],
        json!([
            given(&owner_id, None, "yes"),
            given(&owner_id, Some("2026-12-08"), "no")
        ])
    );

    for path in [&rehearsal.path, &on("2026-12-08")] {
        let path = format!("{path}/answer");
        let withdrawn = band.send(Method::DELETE, &path, &band.owner, &Value::Null);
        assert_eq!(withdrawn.status(), StatusCode::NO_CONTENT);
    }
    assert_eq!(band.synced(&rehearsal)["answers"], json!([]));
}

#[test]
fn only_members_can_be_chosen() {
    let band = Band::new();
    let owner_id = band.user_id(&band.owner);
    let outsider_id = band.user_id(&band.outsider());
    let calendar = band.calendar(&band.path, "Gigs");
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));
    band.choose(&gig, &[&owner_id]);

    assert_eq!(
        band.choose(&gig, &[&owner_id, &outsider_id]),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(band.synced(&gig)["audience"], chosen(&[&owner_id]));
}

#[test]
fn people_who_leave_the_project_leave_its_events() {
    let band = Band::new();
    let editor = band.member("editor");
    let editor_id = band.user_id(&editor);
    let calendar = band.calendar(&band.path, "Gigs");
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));
    band.choose(&gig, &[&editor_id]);
    band.answer(&editor, &gig.path, "yes");

    let path = format!("{}/members/{}", band.path, editor_id.as_str().unwrap());
    let left = band.send(Method::DELETE, &path, &editor, &Value::Null);
    assert_eq!(left.status(), StatusCode::NO_CONTENT);

    let synced = band.synced(&gig);
    assert_eq!(synced["audience"], chosen(&[]));
    assert_eq!(synced["answers"], json!([]));
}

#[test]
fn both_parts_of_a_split_series_keep_participants_and_answers() {
    let band = Band::new();
    let owner_id = band.user_id(&band.owner);
    let calendar = band.calendar(&band.path, "Rehearsals");
    let rehearsal = band.event(&calendar, "Rehearsal", &weekly("2026-12-01"));
    band.choose(&rehearsal, &[&owner_id]);
    band.answer(&band.owner, &rehearsal.path, "yes");
    for date in ["2026-12-08", "2026-12-22"] {
        let path = format!("{}/occurrences/{date}", rehearsal.path);
        band.answer(&band.owner, &path, "no");
    }

    let (_, following) = band.change_following(&rehearsal, "2026-12-15", &json!({}));

    for (event, date) in [(&rehearsal, "2026-12-08"), (&following, "2026-12-22")] {
        let synced = band.synced(event);
        assert_eq!(synced["audience"], chosen(&[&owner_id]));
        assert_eq!(
            synced["answers"],
            json!([
                given(&owner_id, None, "yes"),
                given(&owner_id, Some(date), "no")
            ])
        );
    }
}

#[test]
fn someone_can_be_invited_to_a_single_occurrence() {
    let band = Band::new();
    let (editor, viewer) = (band.member("editor"), band.member("viewer"));
    let [owner_id, guest_id] = [&band.owner, &viewer].map(|token| band.user_id(token));
    let calendar = band.calendar(&band.path, "Rehearsals");
    let rehearsal = band.event(&calendar, "Rehearsal", &weekly("2026-12-01"));
    let on = |date: &str| format!("{}/occurrences/{date}", rehearsal.path);
    let invite = |date: &str, members: &[&Value]| {
        let changes = json!({ "audience": chosen(members) });
        band.change(&editor, &on(date), &changes)
    };
    band.choose(&rehearsal, &[&owner_id]);

    for date in ["2026-12-08", "2026-12-22"] {
        assert_eq!(
            invite(date, &[&owner_id, &guest_id]),
            StatusCode::NO_CONTENT
        );
    }

    let answer = |date: &str| band.answer(&viewer, &on(date), "yes");
    assert_eq!(answer("2026-12-08"), StatusCode::NO_CONTENT);
    assert_eq!(answer("2026-12-15"), StatusCode::FORBIDDEN);
    assert_eq!(
        band.answer(&viewer, &rehearsal.path, "yes"),
        StatusCode::FORBIDDEN
    );
    band.choose(&rehearsal, &[]);
    let synced = band.synced(&rehearsal);
    assert_eq!(synced["audience"], chosen(&[]));
    assert_eq!(
        synced["exceptions"][0]["changes"],
        json!({ "audience": chosen(&[&owner_id, &guest_id]) })
    );
    assert_eq!(
        synced["answers"],
        json!([given(&guest_id, Some("2026-12-08"), "yes")])
    );

    let (_, following) = band.change_following(&rehearsal, "2026-12-15", &json!({}));
    let exceptions = band.synced(&following)["exceptions"].clone();
    assert_eq!(
        exceptions[0]["changes"]["audience"],
        chosen(&[&owner_id, &guest_id])
    );

    invite("2026-12-08", &[&owner_id]);
    assert_eq!(band.synced(&rehearsal)["answers"], json!([]));
    let outsider_id = band.user_id(&band.outsider());
    assert_eq!(
        invite("2026-12-08", &[&outsider_id]),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
