use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::Band;

fn id_in(project_path: &str) -> &str {
    project_path.strip_prefix("/projects/").unwrap()
}

#[test]
fn everyone_arranges_their_own_sidebar() {
    let band = Band::new();
    let viewer = band.member("viewer");
    let calendar = band.calendar(&band.path, "Gigs");
    let personal = band.personal(&viewer);
    let mine = json!({
        "projectOrder": [id_in(&band.path), id_in(&personal)],
        "calendarOrder": [calendar],
        "hiddenProjects": [id_in(&personal)],
        "hiddenCalendars": [calendar],
    });
    let untouched = json!({
        "projectOrder": [],
        "calendarOrder": [],
        "hiddenProjects": [],
        "hiddenCalendars": [],
    });
    let mut other_device = band.listen(&viewer);

    let answer = band.send(Method::PUT, "/sidebar", &viewer, &mine);

    assert_eq!(answer.status(), StatusCode::NO_CONTENT);
    assert_eq!(other_device.next().unwrap(), "projects");
    assert_eq!(band.get::<Value>("/sidebar", &viewer), mine);
    assert_eq!(band.get::<Value>("/sidebar", &band.owner), untouched);
}
