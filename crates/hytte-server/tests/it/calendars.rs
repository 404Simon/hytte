use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::Band;

impl Band {
    fn list(&self, token: &str) -> Response {
        let path = format!("{}/calendars", self.path);
        self.send(Method::GET, &path, token, &Value::Null)
    }

    fn calendars(&self) -> Value {
        self.list(&self.owner).json().unwrap()
    }

    fn create(&self, token: &str, name: &str, color: &str) -> Response {
        let path = format!("{}/calendars", self.path);
        let body = json!({ "name": name, "color": color });
        self.send(Method::POST, &path, token, &body)
    }

    fn replace(&self, token: &str, path: &str, name: &str, color: &str) -> StatusCode {
        let body = json!({ "name": name, "color": color });
        self.send(Method::PUT, path, token, &body).status()
    }

    fn remove(&self, token: &str, path: &str) -> StatusCode {
        self.send(Method::DELETE, path, token, &Value::Null)
            .status()
    }

    fn calendar_path(&self, calendar: &Value) -> String {
        format!(
            "{}/calendars/{}",
            self.path,
            calendar["id"].as_str().unwrap()
        )
    }
}

pub fn no_preferences() -> Value {
    json!({ "color": null, "reminders": { "timed": [], "allDay": [] } })
}

#[test]
fn owners_and_editors_manage_calendars() {
    let band = Band::new();
    let editor = band.member("editor");

    for token in [&band.owner, &editor] {
        let created = band.create(token, "Gigs", "#D50000");
        assert_eq!(created.status(), StatusCode::CREATED);
        let gigs: Value = created.json().unwrap();
        assert_eq!(
            gigs,
            json!({
                "id": gigs["id"], "name": "Gigs", "color": "#d50000", "subscription": null,
                "preferences": no_preferences()
            })
        );
        assert_eq!(band.calendars(), json!([gigs]));

        let path = band.calendar_path(&gigs);
        assert_eq!(
            band.replace(token, &path, "Concerts", "#33b679"),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            band.calendars(),
            json!([{
                "id": gigs["id"], "name": "Concerts", "color": "#33b679", "subscription": null,
                "preferences": no_preferences()
            }])
        );

        assert_eq!(band.remove(token, &path), StatusCode::NO_CONTENT);
        assert_eq!(band.calendars(), json!([]));
        assert_eq!(band.remove(token, &path), StatusCode::NOT_FOUND);
    }
}

#[test]
fn viewers_only_see_calendars() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let gigs: Value = band.create(&band.owner, "Gigs", "#d50000").json().unwrap();
    let path = band.calendar_path(&gigs);

    assert_eq!(band.list(&viewer).json::<Value>().unwrap(), json!([gigs]));
    assert_eq!(
        band.create(&viewer, "Mine", "#33b679").status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        band.replace(&viewer, &path, "Mine", "#33b679"),
        StatusCode::FORBIDDEN
    );
    assert_eq!(band.remove(&viewer, &path), StatusCode::FORBIDDEN);
    assert_eq!(band.calendars(), json!([gigs]));
}

#[test]
fn calendars_are_private_to_the_project() {
    let band = Band::new();
    let outsider = band.outsider();
    let gigs: Value = band.create(&band.owner, "Gigs", "#d50000").json().unwrap();
    let path = band.calendar_path(&gigs);

    for (token, refused) in [
        (&outsider, StatusCode::NOT_FOUND),
        (&band.admin, StatusCode::FORBIDDEN),
    ] {
        assert_eq!(band.list(token).status(), refused);
        assert_eq!(band.create(token, "Mine", "#33b679").status(), refused);
        assert_eq!(band.replace(token, &path, "Mine", "#33b679"), refused);
        assert_eq!(band.remove(token, &path), refused);
    }
    assert_eq!(band.calendars(), json!([gigs]));
}

#[test]
fn a_calendar_is_only_reachable_through_its_own_project() {
    let band = Band::new();
    let gigs: Value = band.create(&band.owner, "Gigs", "#d50000").json().unwrap();
    let other = band.project("Choir");
    let path = format!("{other}/calendars/{}", gigs["id"].as_str().unwrap());

    assert_eq!(
        band.replace(&band.owner, &path, "Mine", "#33b679"),
        StatusCode::NOT_FOUND
    );
    assert_eq!(band.remove(&band.owner, &path), StatusCode::NOT_FOUND);
    assert_eq!(band.calendars(), json!([gigs]));
}

#[test]
fn personal_projects_have_calendars_too() {
    let mut band = Band::new();
    let projects: Value = band
        .send(Method::GET, "/projects", &band.owner, &Value::Null)
        .json()
        .unwrap();
    assert_eq!(projects[0]["kind"], "personal");
    band.path = format!("/projects/{}", projects[0]["id"].as_str().unwrap());

    let home: Value = band.create(&band.owner, "Home", "#33b679").json().unwrap();

    assert_eq!(band.calendars(), json!([home]));
    assert_eq!(band.list(&band.admin).status(), StatusCode::NOT_FOUND);
}

#[test]
fn colors_are_six_digit_hex_codes() {
    let band = Band::new();

    for color in ["", "red", "33b679", "#33b", "#33b67g", "#33b6799", "#ääa"] {
        assert_eq!(
            band.create(&band.owner, "Gigs", color).status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{color}"
        );
    }
}
