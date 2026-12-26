use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::Band;
use crate::event_people::chosen;
use crate::events::{Event, once, timed, weekly};

impl Band {
    fn inbox(&self, token: &str) -> Value {
        self.send(Method::GET, "/inbox", token, &Value::Null)
            .json()
            .unwrap()
    }

    fn news(&self, token: &str) -> Vec<Value> {
        self.inbox(token)["news"].as_array().unwrap().clone()
    }

    fn read_all(&self, token: &str) {
        let until = self.news(token)[0]["id"].clone();
        let body = json!({ "until": until });
        let read = self.send(Method::POST, "/inbox/read", token, &body);
        assert_eq!(read.status(), StatusCode::NO_CONTENT);
    }

    fn act(&self, method: Method, path: &str) {
        let response = self.send(method, path, &self.owner, &Value::Null);
        assert_eq!(response.status(), StatusCode::NO_CONTENT, "{path}");
    }

    fn reschedule(&self, event: &Event, schedule: &Value) {
        let changes = json!({ "schedule": schedule });
        let status = self.change(&self.owner, &event.path, &changes);
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    fn gig(&self, day: &str) -> Event {
        let calendar = self.calendar(&self.path, "Gigs");
        self.event(&calendar, "Gig", &once(day))
    }

    fn rehearsal_from(&self, day: &str) -> Event {
        let calendar = self.calendar(&self.path, "Rehearsals");
        self.event(&calendar, "Rehearsal", &weekly(day))
    }
}

fn details(cancelled: bool, schedule: &Value) -> Value {
    json!({ "cancelled": cancelled, "schedule": schedule, "location": "" })
}

fn moved(from: &Value, to: &Value) -> Value {
    json!({ "kind": "eventChanged", "title": "Gig", "before": details(false, from), "after": details(false, to) })
}

#[test]
fn an_event_invite_stays_until_it_is_answered() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let viewer_id = band.user_id(&viewer);
    let gig = band.gig("2099-12-05");
    assert_eq!(band.inbox(&viewer)["eventInvites"], json!([]));

    band.choose(&gig, &[&viewer_id, &band.user_id(&band.owner)]);

    let project = band.path.strip_prefix("/projects/").unwrap();
    let invites = json!([{
        "eventId": gig.id,
        "projectId": project,
        "date": null,
        "title": "Gig",
        "schedule": once("2099-12-05"),
        "invitedBy": "Bob"
    }]);
    assert_eq!(band.inbox(&viewer)["eventInvites"], invites);
    assert_eq!(band.inbox(&band.owner)["eventInvites"], json!([]));

    band.change(&band.owner, &gig.path, &json!({ "title": "Gig" }));
    band.choose(&gig, &[&viewer_id]);
    assert_eq!(band.inbox(&viewer)["eventInvites"], invites);

    band.answer(&viewer, &gig.path, "maybe");
    assert_eq!(band.inbox(&viewer)["eventInvites"], json!([]));
}

#[test]
fn invites_disappear_with_the_event() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let gig = band.gig("2099-12-05");
    let over = band.gig("2020-12-05");
    for event in [&gig, &over] {
        band.choose(event, &[&band.user_id(&viewer)]);
    }
    let invited = || {
        let inbox = band.inbox(&viewer);
        inbox["eventInvites"].as_array().unwrap().len()
    };

    assert_eq!(invited(), 1);
    band.act(Method::DELETE, &gig.path);
    assert_eq!(invited(), 0);
}

#[test]
fn an_invite_to_one_date_names_the_date() {
    let band = Band::new();
    let (viewer, editor) = (band.member("viewer"), band.member("editor"));
    let [viewer_id, editor_id] = [&viewer, &editor].map(|token| band.user_id(token));
    let rehearsal = band.rehearsal_from("2099-12-01");
    band.choose(&rehearsal, &[&editor_id]);
    let date = format!("{}/occurrences/2099-12-08", rehearsal.path);

    let changes = json!({
        "title": "Recording",
        "audience": chosen(&[&viewer_id, &editor_id])
    });
    band.change(&band.owner, &date, &changes);

    let invites = band.inbox(&viewer)["eventInvites"].clone();
    assert_eq!(invites.as_array().unwrap().len(), 1);
    assert_eq!(invites[0]["date"], "2099-12-08");
    assert_eq!(invites[0]["title"], "Recording");
    assert_eq!(invites[0]["schedule"], once("2099-12-08"));
    let invites = band.inbox(&editor)["eventInvites"].clone();
    assert_eq!(invites.as_array().unwrap().len(), 1);
    assert_eq!(invites[0]["date"], Value::Null);

    band.answer(&viewer, &date, "yes");
    assert_eq!(band.inbox(&viewer)["eventInvites"], json!([]));
}

#[test]
fn several_moves_become_one_piece_of_news() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let days = ["2099-12-05", "2099-12-06", "2099-12-07"].map(once);
    let gig = band.gig("2099-12-05");

    band.reschedule(&gig, &days[1]);
    band.reschedule(&gig, &days[2]);

    let news = band.news(&viewer);
    assert_eq!(news.len(), 1);
    assert_eq!(news[0]["content"], moved(&days[0], &days[2]));
    assert_eq!(news[0]["causedBy"], "Bob");
    assert_eq!(news[0]["read"], false);
    assert_eq!(band.news(&band.owner), Vec::<Value>::new());

    band.reschedule(&gig, &days[0]);
    assert_eq!(band.news(&viewer), Vec::<Value>::new());
}

#[test]
fn a_change_after_reading_is_news_again() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let days = ["2099-12-05", "2099-12-06", "2099-12-07"].map(once);
    let gig = band.gig("2099-12-05");

    band.reschedule(&gig, &days[1]);
    band.read_all(&viewer);
    band.reschedule(&gig, &days[2]);

    let news = band.news(&viewer);
    let seen: Vec<_> = news
        .iter()
        .map(|one| (one["read"].as_bool().unwrap(), one["content"].clone()))
        .collect();
    assert_eq!(
        seen,
        [
            (false, moved(&days[1], &days[2])),
            (true, moved(&days[0], &days[1]))
        ]
    );
}

#[test]
fn cancelling_is_news_and_restoring_takes_it_back() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let gig = band.gig("2099-12-05");
    let rehearsal = band.rehearsal_from("2099-12-01");
    let date = format!("{}/occurrences/2099-12-08", rehearsal.path);

    for (path, day) in [(&gig.path, "2099-12-05"), (&date, "2099-12-08")] {
        band.act(Method::DELETE, path);
        let news = band.news(&viewer);
        assert_eq!(news.len(), 1);
        assert_eq!(news[0]["content"]["after"], details(true, &once(day)));

        band.act(Method::POST, &format!("{path}/restore"));
        assert_eq!(band.news(&viewer), Vec::<Value>::new());
    }
}

#[test]
fn a_deleted_calendar_is_one_piece_of_news() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let calendar = band.calendar(&band.path, "Gigs");
    for day in ["2099-12-05", "2099-12-06"] {
        band.event(&calendar, "Gig", &once(day));
    }
    let path = format!("{}/calendars/{calendar}", band.path);
    let restore = format!("{path}/restore");
    let contents = || -> Vec<Value> {
        let news = band.news(&viewer);
        news.iter().map(|one| one["content"].clone()).collect()
    };
    let gigs = |deleted| json!({ "kind": "calendar", "name": "Gigs", "deleted": deleted });

    band.act(Method::DELETE, &path);
    assert_eq!(contents(), [gigs(true)]);
    assert_eq!(band.news(&band.owner), Vec::<Value>::new());
    band.act(Method::POST, &restore);
    assert_eq!(contents(), Vec::<Value>::new());

    band.act(Method::DELETE, &path);
    band.read_all(&viewer);
    band.act(Method::POST, &restore);
    assert_eq!(contents(), [gigs(false), gigs(true)]);
}

#[test]
fn news_is_only_for_the_people_the_event_is_for() {
    let band = Band::new();
    let (viewer, editor) = (band.member("viewer"), band.member("editor"));
    let rehearsal = band.rehearsal_from("2099-12-01");
    let on = |date: &str| format!("{}/occurrences/{date}", rehearsal.path);
    let audience = |member: &str| json!({ "audience": chosen(&[&band.user_id(member)]) });
    band.change(&band.owner, &rehearsal.path, &audience(&editor));
    band.change(&band.owner, &on("2099-12-08"), &audience(&viewer));
    let count = || [&editor, &viewer].map(|token| band.news(token).len());

    let late = json!({ "span": timed("2099-12-15", "20:00", "22:00") });
    band.change(&band.owner, &on("2099-12-15"), &late);
    assert_eq!(count(), [1, 0]);
    let late = json!({ "span": timed("2099-12-08", "20:00", "22:00") });
    band.change(&band.owner, &on("2099-12-08"), &late);
    assert_eq!(count(), [1, 1]);

    band.act(Method::DELETE, &rehearsal.path);
    assert_eq!(count(), [2, 2]);
}

#[test]
fn changes_that_do_not_matter_are_not_news() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let gig = band.gig("2099-12-05");
    let over = band.gig("2020-12-05");

    band.change(&band.owner, &gig.path, &json!({ "title": "Concert" }));
    band.reschedule(&over, &once("2020-12-06"));

    assert_eq!(band.news(&viewer), Vec::<Value>::new());
}

#[test]
fn whoever_created_an_event_hears_about_answers() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let gig = band.gig("2099-12-05");
    let withdraw = || {
        let path = format!("{}/answer", gig.path);
        band.send(Method::DELETE, &path, &viewer, &Value::Null);
    };
    let answers = || -> Vec<Value> {
        let news = band.news(&band.owner);
        news.iter().map(|one| one["content"].clone()).collect()
    };
    let answered =
        |answer: Option<&str>| json!({ "kind": "eventAnswered", "title": "Gig", "answer": answer });

    withdraw();
    band.answer(&band.owner, &gig.path, "yes");
    assert_eq!(answers(), Vec::<Value>::new());

    band.answer(&viewer, &gig.path, "no");
    band.answer(&viewer, &gig.path, "yes");
    assert_eq!(answers(), [answered(Some("yes"))]);

    band.read_all(&band.owner);
    withdraw();
    assert_eq!(answers(), [answered(None), answered(Some("yes"))]);
}

#[test]
fn leaving_a_project_hides_its_news() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let gig = band.gig("2099-12-05");
    band.reschedule(&gig, &once("2099-12-06"));

    let id = band.user_id(&viewer);
    let path = format!("{}/members/{}", band.path, id.as_str().unwrap());
    band.act(Method::DELETE, &path);

    assert_eq!(band.news(&viewer), Vec::<Value>::new());
}

#[test]
fn other_devices_learn_about_the_inbox() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let outsider = band.outsider();
    let gig = band.gig("2099-12-05");
    band.reschedule(&gig, &once("2099-12-06"));
    let mut viewer_device = band.listen(&viewer);
    let mut outsider_device = band.listen(&outsider);

    band.read_all(&viewer);
    let user: Value = band.server.me(&outsider).json().unwrap();
    let invite = json!({ "email": user["email"], "role": "viewer", "language": "en" });
    let path = format!("{}/invites", band.path);
    let invited = band.send(Method::POST, &path, &band.owner, &invite);
    assert_eq!(invited.status(), StatusCode::CREATED);

    assert_eq!(viewer_device.next().unwrap(), "inbox");
    assert_eq!(outsider_device.next().unwrap(), "inbox");
}
