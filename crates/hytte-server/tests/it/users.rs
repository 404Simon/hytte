use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

#[test]
fn admins_create_members() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let admin = server.token(EMAIL, PASSWORD);
    let create = |email: &str, name: &str, password: &str| {
        server
            .request(Method::POST, "/users")
            .bearer_auth(&admin)
            .json(&json!({ "email": email, "name": name, "password": password }))
            .send()
            .unwrap()
    };

    let created = create("bob@example.org", " Bob ", "battery staple");

    assert_eq!(created.status(), StatusCode::CREATED);
    let bob: Value = created.json().unwrap();
    assert_eq!(bob["name"], "Bob");
    assert_eq!(bob["role"], "member");
    assert_eq!(
        server.login("bob@example.org", "battery staple").status(),
        StatusCode::OK
    );
    assert_eq!(
        create("BOB@example.org", "Bobby", "battery staple").status(),
        StatusCode::CONFLICT
    );
    for (email, name, password) in [
        ("eve", "Eve", "battery staple"),
        ("eve@example.org", " ", "battery staple"),
        ("eve@example.org", "Eve", "too short"),
    ] {
        assert_eq!(
            create(email, name, password).status(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }

    let users: Value = server
        .request(Method::GET, "/users")
        .bearer_auth(&admin)
        .send()
        .unwrap()
        .json()
        .unwrap();
    let emails: Vec<_> = users
        .as_array()
        .unwrap()
        .iter()
        .map(|user| &user["email"])
        .collect();
    assert_eq!(emails, [EMAIL, "bob@example.org"]);
}

#[test]
fn only_admins_manage_accounts() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    server.add_member(
        &server.token(EMAIL, PASSWORD),
        "bob@example.org",
        "battery staple",
    );
    let member = server.token("bob@example.org", "battery staple");
    let eve = json!({ "email": "eve@example.org", "name": "Eve", "password": "battery staple" });

    for (method, path) in [
        (Method::GET, "/users"),
        (Method::POST, "/users"),
        (Method::PATCH, "/users/0192f0f1-8a0c-7d3e-9b1a-2c3d4e5f6a7b"),
        (
            Method::DELETE,
            "/users/0192f0f1-8a0c-7d3e-9b1a-2c3d4e5f6a7b",
        ),
        (
            Method::POST,
            "/users/0192f0f1-8a0c-7d3e-9b1a-2c3d4e5f6a7b/password-reset",
        ),
        (Method::GET, "/admin/projects"),
        (Method::GET, "/admin/settings"),
        (Method::PUT, "/admin/settings"),
        (Method::GET, "/invites"),
        (Method::POST, "/invites"),
        (
            Method::DELETE,
            "/invites/0192f0f1-8a0c-7d3e-9b1a-2c3d4e5f6a7b",
        ),
    ] {
        let request = || server.request(method.clone(), path).json(&eve);
        let as_member = request().bearer_auth(&member).send().unwrap();
        assert_eq!(as_member.status(), StatusCode::FORBIDDEN, "{method} {path}");
        let anonymous = request().send().unwrap();
        assert_eq!(
            anonymous.status(),
            StatusCode::UNAUTHORIZED,
            "{method} {path}"
        );
    }
}

struct Team {
    server: Server,
    ada: String,
    ada_path: String,
    bob: String,
    bob_path: String,
    _dir: TempDir,
}

impl Team {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::start(&mut command_with_admin(dir.path()));
        let ada = server.token(EMAIL, PASSWORD);
        let path = |user: &Value| format!("/users/{}", user["id"].as_str().unwrap());
        let ada_path = path(&server.me(&ada).json().unwrap());
        let bob_path = path(&server.add_member(&ada, "bob@example.org", "battery staple"));
        let bob = server.token("bob@example.org", "battery staple");
        Self {
            server,
            ada,
            ada_path,
            bob,
            bob_path,
            _dir: dir,
        }
    }

    fn set_role(&self, token: &str, path: &str, role: &str) -> StatusCode {
        self.server
            .request(Method::PATCH, path)
            .bearer_auth(token)
            .json(&json!({ "role": role }))
            .send()
            .unwrap()
            .status()
    }

    fn remove(&self, token: &str, path: &str) -> StatusCode {
        self.server
            .request(Method::DELETE, path)
            .bearer_auth(token)
            .send()
            .unwrap()
            .status()
    }
}

#[test]
fn a_new_role_applies_to_open_sessions() {
    let team = Team::new();

    let promoted = team.set_role(&team.ada, &team.bob_path, "admin");
    assert_eq!(promoted, StatusCode::NO_CONTENT);

    let demoted = team.set_role(&team.bob, &team.ada_path, "member");
    assert_eq!(demoted, StatusCode::NO_CONTENT);
    let refused = team.set_role(&team.ada, &team.ada_path, "admin");
    assert_eq!(refused, StatusCode::FORBIDDEN);
}

#[test]
fn removing_a_user_ends_their_access() {
    let team = Team::new();

    let removed = team.remove(&team.ada, &team.bob_path);

    assert_eq!(removed, StatusCode::NO_CONTENT);
    assert_eq!(team.server.me(&team.bob).status(), StatusCode::UNAUTHORIZED);
    let login = team.server.login("bob@example.org", "battery staple");
    assert_eq!(login.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        team.remove(&team.ada, &team.bob_path),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        team.set_role(&team.ada, &team.bob_path, "admin"),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn the_last_admin_stays() {
    let team = Team::new();

    assert_eq!(
        team.set_role(&team.ada, &team.ada_path, "member"),
        StatusCode::CONFLICT
    );
    assert_eq!(team.remove(&team.ada, &team.ada_path), StatusCode::CONFLICT);
    let ada: Value = team.server.me(&team.ada).json().unwrap();
    assert_eq!(ada["role"], "admin");

    team.set_role(&team.ada, &team.bob_path, "admin");
    assert_eq!(
        team.remove(&team.ada, &team.ada_path),
        StatusCode::NO_CONTENT
    );
}
