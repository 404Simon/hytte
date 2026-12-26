use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

const BOB: &str = "bob@example.org";
const EVE: &str = "eve@example.org";
const LEA: &str = "lea@example.org";

struct Band {
    server: Server,
    admin: String,
    bob: String,
    eve: String,
    path: String,
    _dir: TempDir,
}

impl Band {
    fn owned_by_bob() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::start(&mut command_with_admin(dir.path()));
        let admin = server.token(EMAIL, PASSWORD);
        let [bob, eve, _] = [BOB, EVE, LEA].map(|email| {
            server.add_member(&admin, email, PASSWORD);
            server.token(email, PASSWORD)
        });
        let project: Value = server
            .request(Method::POST, "/projects")
            .bearer_auth(&bob)
            .json(&json!({ "name": "Band" }))
            .send()
            .unwrap()
            .json()
            .unwrap();
        Self {
            path: format!("/projects/{}", project["id"].as_str().unwrap()),
            server,
            admin,
            bob,
            eve,
            _dir: dir,
        }
    }

    fn members(&self, token: &str) -> Response {
        self.server
            .request(Method::GET, &format!("{}/members", self.path))
            .bearer_auth(token)
            .send()
            .unwrap()
    }

    fn roles(&self) -> Vec<(String, String)> {
        let members: Vec<Value> = self.members(&self.admin).json().unwrap();
        members
            .iter()
            .map(|member| {
                let text = |key: &str| member[key].as_str().unwrap().to_owned();
                (text("email"), text("role"))
            })
            .collect()
    }

    fn add(&self, token: &str, email: &str, role: &str) -> StatusCode {
        self.server
            .request(Method::POST, &format!("{}/members", self.path))
            .bearer_auth(token)
            .json(&json!({ "email": email, "role": role }))
            .send()
            .unwrap()
            .status()
    }

    fn member_path(&self, token: &str) -> String {
        format!("{}/members/{}", self.path, self.user_id(token))
    }

    fn user_id(&self, token: &str) -> String {
        let user: Value = self.server.me(token).json().unwrap();
        user["id"].as_str().unwrap().to_owned()
    }

    fn set_role(&self, token: &str, member: &str, role: &str) -> StatusCode {
        self.server
            .request(Method::PATCH, &self.member_path(member))
            .bearer_auth(token)
            .json(&json!({ "role": role }))
            .send()
            .unwrap()
            .status()
    }

    fn remove(&self, token: &str, member: &str) -> StatusCode {
        self.server
            .request(Method::DELETE, &self.member_path(member))
            .bearer_auth(token)
            .send()
            .unwrap()
            .status()
    }

    fn remove_account(&self, member: &str) {
        self.server
            .request(Method::DELETE, &format!("/users/{}", self.user_id(member)))
            .bearer_auth(&self.admin)
            .send()
            .unwrap()
            .error_for_status()
            .unwrap();
    }
}

fn roles<const N: usize>(expected: [(&str, &str); N]) -> Vec<(String, String)> {
    expected
        .map(|(email, role)| (email.to_owned(), role.to_owned()))
        .into()
}

#[test]
fn owners_add_change_and_remove_members() {
    let band = Band::owned_by_bob();

    assert_eq!(band.add(&band.bob, EVE, "viewer"), StatusCode::CREATED);

    assert_eq!(band.members(&band.eve).status(), StatusCode::OK);
    assert_eq!(band.roles(), roles([(BOB, "owner"), (EVE, "viewer")]));
    assert_eq!(band.add(&band.bob, EVE, "editor"), StatusCode::CONFLICT);
    assert_eq!(
        band.add(&band.bob, "nobody@example.org", "viewer"),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    assert_eq!(
        band.set_role(&band.bob, &band.eve, "editor"),
        StatusCode::NO_CONTENT
    );
    assert_eq!(band.roles(), roles([(BOB, "owner"), (EVE, "editor")]));

    assert_eq!(band.remove(&band.bob, &band.eve), StatusCode::NO_CONTENT);
    assert_eq!(band.members(&band.eve).status(), StatusCode::NOT_FOUND);
    assert_eq!(band.remove(&band.bob, &band.eve), StatusCode::NOT_FOUND);
    assert_eq!(
        band.set_role(&band.bob, &band.eve, "viewer"),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn editors_and_viewers_can_only_leave() {
    for role in ["editor", "viewer"] {
        let band = Band::owned_by_bob();
        band.add(&band.bob, EVE, role);

        assert_eq!(band.add(&band.eve, LEA, "viewer"), StatusCode::FORBIDDEN);
        assert_eq!(
            band.set_role(&band.eve, &band.eve, "owner"),
            StatusCode::FORBIDDEN
        );
        assert_eq!(band.remove(&band.eve, &band.bob), StatusCode::FORBIDDEN);

        assert_eq!(band.remove(&band.eve, &band.eve), StatusCode::NO_CONTENT);
        assert_eq!(band.roles(), roles([(BOB, "owner")]));
    }
}

#[test]
fn outsiders_cannot_see_or_join() {
    let band = Band::owned_by_bob();

    assert_eq!(band.members(&band.eve).status(), StatusCode::NOT_FOUND);
    assert_eq!(band.add(&band.eve, EVE, "owner"), StatusCode::NOT_FOUND);
    assert_eq!(band.remove(&band.eve, &band.bob), StatusCode::NOT_FOUND);
    assert_eq!(band.roles(), roles([(BOB, "owner")]));
}

#[test]
fn a_project_keeps_an_owner() {
    let band = Band::owned_by_bob();
    band.add(&band.bob, EVE, "editor");

    assert_eq!(
        band.set_role(&band.bob, &band.bob, "viewer"),
        StatusCode::CONFLICT
    );
    assert_eq!(band.remove(&band.bob, &band.bob), StatusCode::CONFLICT);

    band.set_role(&band.bob, &band.eve, "owner");
    assert_eq!(band.remove(&band.bob, &band.bob), StatusCode::NO_CONTENT);
    assert_eq!(band.roles(), roles([(EVE, "owner")]));
}

#[test]
fn admins_fix_ownership_and_join_visibly() {
    let band = Band::owned_by_bob();
    band.add(&band.bob, EVE, "viewer");

    assert_eq!(
        band.set_role(&band.admin, &band.eve, "owner"),
        StatusCode::NO_CONTENT
    );
    assert_eq!(band.add(&band.admin, EMAIL, "viewer"), StatusCode::CREATED);

    assert_eq!(
        band.roles(),
        roles([(BOB, "owner"), (EVE, "owner"), (EMAIL, "viewer")])
    );
}

#[test]
fn personal_projects_stay_personal() {
    let mut band = Band::owned_by_bob();
    let projects: Value = band
        .server
        .request(Method::GET, "/projects")
        .bearer_auth(&band.bob)
        .send()
        .unwrap()
        .json()
        .unwrap();
    band.path = format!("/projects/{}", projects[0]["id"].as_str().unwrap());

    assert_eq!(band.members(&band.bob).status(), StatusCode::OK);
    assert_eq!(band.add(&band.bob, EVE, "viewer"), StatusCode::CONFLICT);
    assert_eq!(band.remove(&band.bob, &band.bob), StatusCode::CONFLICT);
    assert_eq!(band.members(&band.admin).status(), StatusCode::NOT_FOUND);
    assert_eq!(band.add(&band.admin, EMAIL, "owner"), StatusCode::NOT_FOUND);
}

#[test]
fn the_longest_standing_editor_replaces_a_removed_owner() {
    let band = Band::owned_by_bob();
    band.add(&band.bob, EMAIL, "viewer");
    band.add(&band.bob, LEA, "editor");
    band.add(&band.bob, EVE, "editor");

    band.remove_account(&band.bob);

    assert_eq!(
        band.roles(),
        roles([(EMAIL, "viewer"), (LEA, "owner"), (EVE, "editor")])
    );
}

#[test]
fn the_longest_standing_viewer_replaces_an_owner_without_editors() {
    let band = Band::owned_by_bob();
    band.add(&band.bob, LEA, "viewer");
    band.add(&band.bob, EVE, "viewer");

    band.remove_account(&band.bob);

    assert_eq!(band.roles(), roles([(LEA, "owner"), (EVE, "viewer")]));
}
