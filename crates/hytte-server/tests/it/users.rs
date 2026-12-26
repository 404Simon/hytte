use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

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
    let bob = json!({ "email": "bob@example.org", "name": "Bob", "password": "battery staple" });
    server
        .request(Method::POST, "/users")
        .bearer_auth(server.token(EMAIL, PASSWORD))
        .json(&bob)
        .send()
        .unwrap()
        .error_for_status()
        .unwrap();
    let member = server.token("bob@example.org", "battery staple");
    let eve = json!({ "email": "eve@example.org", "name": "Eve", "password": "battery staple" });

    for (method, path) in [
        (Method::GET, "/users"),
        (Method::POST, "/users"),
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
