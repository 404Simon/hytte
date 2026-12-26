use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

fn invite(server: &Server, admin: &str) -> Value {
    server
        .request(Method::POST, "/invites")
        .bearer_auth(admin)
        .json(&json!({}))
        .send()
        .unwrap()
        .json()
        .unwrap()
}

fn open_invites(server: &Server, admin: &str) -> Value {
    server
        .request(Method::GET, "/invites")
        .bearer_auth(admin)
        .send()
        .unwrap()
        .json()
        .unwrap()
}

fn accept(server: &Server, invite: &Value, email: &str) -> Response {
    server
        .request(Method::POST, "/invites/accept")
        .json(&json!({
            "token": invite["token"],
            "email": email,
            "name": "Bob",
            "password": "battery staple",
            "language": "en"
        }))
        .send()
        .unwrap()
}

#[test]
fn an_invite_creates_one_member() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let admin = server.token(EMAIL, PASSWORD);
    let invite = invite(&server, &admin);
    assert_eq!(
        open_invites(&server, &admin),
        json!([{ "id": invite["id"], "email": null, "expiresAt": invite["expiresAt"] }])
    );

    let taken = accept(&server, &invite, EMAIL);
    assert_eq!(taken.status(), StatusCode::CONFLICT);

    let accepted = accept(&server, &invite, "bob@example.org");
    assert_eq!(accepted.status(), StatusCode::CREATED);
    let body: Value = accepted.json().unwrap();
    assert_eq!(body["user"]["role"], "member");
    let me: Value = server
        .request(Method::GET, "/auth/me")
        .bearer_auth(body["token"].as_str().unwrap())
        .send()
        .unwrap()
        .json()
        .unwrap();
    assert_eq!(me, body["user"]);

    let reused = accept(&server, &invite, "eve@example.org");
    assert_eq!(reused.status(), StatusCode::NOT_FOUND);
    assert_eq!(open_invites(&server, &admin), json!([]));
}

#[test]
fn a_revoked_invite_cannot_be_used() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let admin = server.token(EMAIL, PASSWORD);
    let invite = invite(&server, &admin);
    let revoke = || {
        server
            .request(
                Method::DELETE,
                &format!("/invites/{}", invite["id"].as_str().unwrap()),
            )
            .bearer_auth(&admin)
            .send()
            .unwrap()
            .status()
    };

    assert_eq!(revoke(), StatusCode::NO_CONTENT);

    assert_eq!(revoke(), StatusCode::NOT_FOUND);
    let refused = accept(&server, &invite, "bob@example.org");
    assert_eq!(refused.status(), StatusCode::NOT_FOUND);
}
