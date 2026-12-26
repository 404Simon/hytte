use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::Band;
use crate::events::{once, weekly};

impl Band {
    fn trash(&self) -> Value {
        let path = format!("{}/trash", self.path);
        self.send(Method::GET, &path, &self.owner, &Value::Null)
            .json()
            .unwrap()
    }

    fn status(&self, method: Method, path: &str, token: &str) -> StatusCode {
        self.send(method, path, token, &Value::Null).status()
    }

    fn deletes_and_restores(&self, path: &str, kind: &str) -> Value {
        let restore = format!("{path}/restore");
        let before = self.december();
        assert_eq!(
            self.status(Method::POST, &restore, &self.owner),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            self.status(Method::DELETE, path, &self.owner),
            StatusCode::NO_CONTENT
        );
        assert_ne!(self.december(), before);
        let trashed = self.trash()[kind][0].clone();
        assert_eq!(
            self.status(Method::POST, &restore, &self.owner),
            StatusCode::NO_CONTENT
        );
        assert_eq!(self.december(), before);
        assert_eq!(
            self.trash(),
            json!({ "calendars": [], "events": [], "occurrences": [] })
        );
        trashed
    }
}

#[test]
fn everything_deleted_can_be_restored() {
    let band = Band::new();
    let calendar = band.calendar(&band.path, "Gigs");
    let calendar_path = format!("{}/calendars/{calendar}", band.path);
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));
    let rehearsal = band.event(&calendar, "Rehearsal", &weekly("2026-12-01"));
    let eighth = format!("{}/occurrences/2026-12-08", rehearsal.path);

    let trashed = band.deletes_and_restores(&calendar_path, "calendars");
    assert_eq!(trashed["name"], "Gigs");
    let trashed = band.deletes_and_restores(&gig.path, "events");
    assert_eq!(trashed["title"], "Gig");
    assert_eq!(trashed["firstDay"], "2026-12-05");
    let trashed = band.deletes_and_restores(&eighth, "occurrences");
    assert_eq!(trashed["title"], "Rehearsal");
    assert_eq!(trashed["date"], "2026-12-08");
}

#[test]
fn deleted_things_cannot_be_used() {
    let band = Band::new();
    let calendar = band.calendar(&band.path, "Gigs");
    let calendar_path = format!("{}/calendars/{calendar}", band.path);
    let kept = band.event(&calendar, "Gig", &once("2026-12-05"));
    let removed = band.event(&calendar, "Party", &once("2026-12-06"));
    let changes = json!({ "title": "Mine" });

    band.status(Method::DELETE, &removed.path, &band.owner);
    assert_eq!(
        band.change(&band.owner, &removed.path, &changes),
        StatusCode::NOT_FOUND
    );
    band.status(Method::DELETE, &calendar_path, &band.owner);
    assert_eq!(
        band.change(&band.owner, &kept.path, &changes),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        band.status(Method::DELETE, &calendar_path, &band.owner),
        StatusCode::NOT_FOUND
    );
    let restore = format!("{}/restore", removed.path);
    assert_eq!(
        band.status(Method::POST, &restore, &band.owner),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn only_owners_and_editors_use_the_trash() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let editor = band.member("editor");
    let outsider = band.outsider();
    let calendar = band.calendar(&band.path, "Gigs");
    let gig = band.event(&calendar, "Gig", &once("2026-12-05"));
    band.status(Method::DELETE, &gig.path, &band.owner);
    let restore = format!("{}/restore", gig.path);
    let trash = format!("{}/trash", band.path);

    for (token, refused) in [
        (&viewer, StatusCode::FORBIDDEN),
        (&outsider, StatusCode::NOT_FOUND),
    ] {
        assert_eq!(band.status(Method::GET, &trash, token), refused);
        assert_eq!(band.status(Method::POST, &restore, token), refused);
    }
    assert_eq!(band.december(), Vec::<Value>::new());
    assert_eq!(band.status(Method::GET, &trash, &editor), StatusCode::OK);
    assert_eq!(
        band.status(Method::POST, &restore, &editor),
        StatusCode::NO_CONTENT
    );
}
