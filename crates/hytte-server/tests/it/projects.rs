use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

struct Fixture {
    server: Server,
    ada: String,
    bob: String,
    _dir: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::start(&mut command_with_admin(dir.path()));
        let ada = server.token(EMAIL, PASSWORD);
        server.add_member(&ada, "bob@example.org", "battery staple");
        let bob = server.token("bob@example.org", "battery staple");
        Self {
            server,
            ada,
            bob,
            _dir: dir,
        }
    }

    fn list(&self, token: &str) -> Vec<Value> {
        self.server
            .request(Method::GET, "/projects")
            .bearer_auth(token)
            .send()
            .unwrap()
            .json()
            .unwrap()
    }

    fn create(&self, token: &str, name: &str) -> Response {
        self.server
            .request(Method::POST, "/projects")
            .bearer_auth(token)
            .json(&json!({ "name": name }))
            .send()
            .unwrap()
    }

    fn rename(&self, token: &str, project: &Value, name: &str) -> StatusCode {
        self.server
            .request(Method::PATCH, &path(project))
            .bearer_auth(token)
            .json(&json!({ "name": name }))
            .send()
            .unwrap()
            .status()
    }

    fn remove(&self, token: &str, project: &Value) -> StatusCode {
        self.server
            .request(Method::DELETE, &path(project))
            .bearer_auth(token)
            .send()
            .unwrap()
            .status()
    }
}

fn path(project: &Value) -> String {
    format!("/projects/{}", project["id"].as_str().unwrap())
}

#[test]
fn everyone_has_a_personal_project() {
    let fixture = Fixture::new();
    let [ada] = &fixture.list(&fixture.ada)[..] else {
        panic!("ada has one project");
    };
    let [bob] = &fixture.list(&fixture.bob)[..] else {
        panic!("bob has one project");
    };

    assert_eq!(
        ada,
        &json!({ "id": ada["id"], "kind": "personal", "role": "owner", "revision": 0 })
    );
    assert_ne!(ada["id"], bob["id"]);
    assert_eq!(
        fixture.rename(&fixture.ada, ada, "Mine"),
        StatusCode::CONFLICT
    );
    assert_eq!(fixture.remove(&fixture.ada, ada), StatusCode::CONFLICT);
}

#[test]
fn owners_create_rename_and_delete_projects() {
    let fixture = Fixture::new();
    let created = fixture.create(&fixture.bob, "Band");
    assert_eq!(created.status(), StatusCode::CREATED);
    let band: Value = created.json().unwrap();
    assert_eq!(
        band,
        json!({ "id": band["id"], "kind": "shared", "name": "Band", "role": "owner", "revision": 0 })
    );
    assert_eq!(fixture.list(&fixture.bob)[1], band);

    assert_eq!(
        fixture.rename(&fixture.bob, &band, "Choir"),
        StatusCode::NO_CONTENT
    );
    assert_eq!(fixture.list(&fixture.bob)[1]["name"], "Choir");

    assert_eq!(fixture.remove(&fixture.bob, &band), StatusCode::NO_CONTENT);
    assert_eq!(fixture.list(&fixture.bob).len(), 1);
}

#[test]
fn projects_are_hidden_from_other_members() {
    let fixture = Fixture::new();
    let band: Value = fixture.create(&fixture.ada, "Band").json().unwrap();

    assert_eq!(fixture.list(&fixture.bob).len(), 1);
    assert_eq!(
        fixture.rename(&fixture.bob, &band, "Mine"),
        StatusCode::NOT_FOUND
    );
    assert_eq!(fixture.remove(&fixture.bob, &band), StatusCode::NOT_FOUND);
    assert_eq!(fixture.list(&fixture.ada)[1], band);
}

#[test]
fn admins_manage_shared_projects_but_not_personal_ones() {
    let fixture = Fixture::new();
    let band: Value = fixture.create(&fixture.bob, "Band").json().unwrap();
    let list_shared = || -> Value {
        fixture
            .server
            .request(Method::GET, "/admin/projects")
            .bearer_auth(&fixture.ada)
            .send()
            .unwrap()
            .json()
            .unwrap()
    };

    assert_eq!(list_shared(), json!([{ "id": band["id"], "name": "Band" }]));
    assert_eq!(fixture.list(&fixture.ada).len(), 1);

    let personal = &fixture.list(&fixture.bob)[0];
    assert_eq!(
        fixture.remove(&fixture.ada, personal),
        StatusCode::NOT_FOUND
    );

    assert_eq!(
        fixture.rename(&fixture.ada, &band, "Choir"),
        StatusCode::NO_CONTENT
    );
    assert_eq!(fixture.list(&fixture.bob)[1]["name"], "Choir");
    assert_eq!(fixture.remove(&fixture.ada, &band), StatusCode::NO_CONTENT);
    assert_eq!(list_shared(), json!([]));
}
