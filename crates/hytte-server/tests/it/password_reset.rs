use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};
use crate::smtp::Inbox;

const NEW_PASSWORD: &str = "a new password";

fn forgot(server: &Server, email: &str) -> StatusCode {
    server
        .request(Method::POST, "/auth/password/forgot")
        .json(&json!({ "email": email }))
        .send()
        .unwrap()
        .status()
}

fn reset(server: &Server, token: &str) -> Response {
    server
        .request(Method::POST, "/auth/password/reset")
        .json(&json!({ "token": token, "newPassword": NEW_PASSWORD }))
        .send()
        .unwrap()
}

fn create_reset(server: &Server, admin: &str, user_id: &str) -> Response {
    server
        .request(Method::POST, &format!("/users/{user_id}/password-reset"))
        .bearer_auth(admin)
        .send()
        .unwrap()
}

#[test]
fn an_emailed_link_sets_a_new_password_once() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    let old_session = server.token(EMAIL, PASSWORD);

    assert_eq!(forgot(&server, EMAIL), StatusCode::ACCEPTED);

    let mail = inbox.next();
    assert_eq!(mail.to, EMAIL);
    assert_eq!(mail.subject, "Reset your Hytte password");
    let token = mail.token("reset-password");
    let response = reset(&server, token);
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response.json().unwrap();
    let new_session = body["token"].as_str().unwrap();
    assert_eq!(server.me(new_session).status(), StatusCode::OK);
    assert_eq!(server.me(&old_session).status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        server.login(EMAIL, PASSWORD).status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(server.login(EMAIL, NEW_PASSWORD).status(), StatusCode::OK);
    assert_eq!(reset(&server, token).status(), StatusCode::NOT_FOUND);
}

#[test]
fn unknown_addresses_look_the_same_but_get_no_email() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    server.set_language(&server.token(EMAIL, PASSWORD), "de");

    assert_eq!(forgot(&server, "eve@example.org"), StatusCode::ACCEPTED);
    assert_eq!(forgot(&server, EMAIL), StatusCode::ACCEPTED);

    let mail = inbox.next();
    assert_eq!(mail.to, EMAIL);
    assert_eq!(mail.subject, "Neues Passwort für Hytte");
    assert!(inbox.is_empty());
}

#[test]
fn an_account_has_up_to_three_emailed_links() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    let admin = server.token(EMAIL, PASSWORD);
    server.add_member(&admin, "bob@example.org", "battery staple");

    let mails: Vec<_> = (0..3)
        .map(|_| {
            forgot(&server, EMAIL);
            inbox.next()
        })
        .collect();
    forgot(&server, EMAIL);
    forgot(&server, "bob@example.org");

    assert_eq!(inbox.next().to, "bob@example.org");
    assert!(inbox.is_empty());
    let [first, _, last] = mails.try_into().ok().unwrap();
    let used = reset(&server, first.token("reset-password"));
    assert_eq!(used.status(), StatusCode::OK);
    let refused = reset(&server, last.token("reset-password"));
    assert_eq!(refused.status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_client_asks_for_five_links_an_hour() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    for _ in 0..5 {
        assert_eq!(forgot(&server, "eve@example.org"), StatusCode::ACCEPTED);
    }

    assert_eq!(forgot(&server, EMAIL), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(server.login(EMAIL, PASSWORD).status(), StatusCode::OK);
}

#[test]
fn a_new_link_from_an_admin_replaces_the_one_before() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    let admin = server.token(EMAIL, PASSWORD);
    let bob = server.add_member(&admin, "bob@example.org", "battery staple");
    forgot(&server, "bob@example.org");
    let emailed = inbox.next();
    let [replaced, _] = [(); 2].map(|()| {
        let created = create_reset(&server, &admin, bob["id"].as_str().unwrap());
        created.json::<Value>().unwrap()
    });

    let refused = reset(&server, replaced["token"].as_str().unwrap());
    assert_eq!(refused.status(), StatusCode::NOT_FOUND);
    let accepted = reset(&server, emailed.token("reset-password"));
    assert_eq!(accepted.status(), StatusCode::OK);
}

#[test]
fn admins_create_links_without_email() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let admin = server.token(EMAIL, PASSWORD);
    let bob = server.add_member(&admin, "bob@example.org", "battery staple");
    let bob_id = bob["id"].as_str().unwrap();
    assert_eq!(
        forgot(&server, "bob@example.org"),
        StatusCode::NOT_IMPLEMENTED
    );

    let created = create_reset(&server, &admin, bob_id);

    assert_eq!(created.status(), StatusCode::CREATED);
    let body: Value = created.json().unwrap();
    let response = reset(&server, body["token"].as_str().unwrap());
    assert_eq!(response.json::<Value>().unwrap()["user"], bob);
    let nobody = create_reset(&server, &admin, "0192f0f1-8a0c-7d3e-9b1a-2c3d4e5f6a7b");
    assert_eq!(nobody.status(), StatusCode::NOT_FOUND);
}

#[test]
fn changing_the_password_cancels_open_links() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let admin = server.token(EMAIL, PASSWORD);
    let ada: Value = server.me(&admin).json().unwrap();
    let created = create_reset(&server, &admin, ada["id"].as_str().unwrap());
    let body: Value = created.json().unwrap();

    server
        .request(Method::POST, "/auth/password")
        .bearer_auth(&admin)
        .json(&json!({ "currentPassword": PASSWORD, "newPassword": "battery staple" }))
        .send()
        .unwrap()
        .error_for_status()
        .unwrap();

    let refused = reset(&server, body["token"].as_str().unwrap());
    assert_eq!(refused.status(), StatusCode::NOT_FOUND);
}
