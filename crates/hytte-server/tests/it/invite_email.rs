use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};
use crate::smtp::Inbox;

fn invite(server: &Server, admin: &str, email: &str) -> Response {
    server
        .request(Method::POST, "/invites")
        .bearer_auth(admin)
        .json(&json!({ "email": email }))
        .send()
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

#[test]
fn sends_a_link_that_creates_an_account() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    let admin = server.token(EMAIL, PASSWORD);

    let response = invite(&server, &admin, "bob@example.org");

    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(open_invites(&server, &admin)[0]["email"], "bob@example.org");
    let mail = inbox.next();
    assert_eq!(mail.to, "bob@example.org");
    assert_eq!(mail.subject, "ada invited you to Hytte");
    let token = mail.token("invite");
    let accepted = server
        .request(Method::POST, "/invites/accept")
        .json(&json!({
            "token": token,
            "email": "bob@example.org",
            "name": "Bob",
            "password": "battery staple",
            "language": "de"
        }))
        .send()
        .unwrap();
    assert_eq!(accepted.status(), StatusCode::CREATED);
    let accepted: Value = accepted.json().unwrap();
    assert_eq!(accepted["user"]["language"], "de");
}

#[test]
fn writes_in_the_language_of_the_inviter() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    let admin = server.token(EMAIL, PASSWORD);

    server.set_language(&admin, "de");
    invite(&server, &admin, "bob@example.org");

    let mail = inbox.next();
    assert_eq!(mail.subject, "ada hat dich zu Hytte eingeladen");
    assert!(mail.body.contains("einer App für gemeinsame Kalender"));
}

#[test]
fn does_not_invite_people_with_an_account() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    let admin = server.token(EMAIL, PASSWORD);

    let response = invite(&server, &admin, EMAIL);

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert!(inbox.is_empty());
    assert_eq!(open_invites(&server, &admin), json!([]));
}

#[test]
fn reports_emails_it_cannot_send() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start_with_mail(dir.path(), "smtp://127.0.0.1:1");
    let admin = server.token(EMAIL, PASSWORD);

    let failed = invite(&server, &admin, "bob@example.org");

    assert_eq!(failed.status(), StatusCode::BAD_GATEWAY);
    assert_eq!(open_invites(&server, &admin), json!([]));
    server.terminate();

    let server = Server::start(&mut command_with_admin(dir.path()));
    let disabled = invite(&server, &admin, "bob@example.org");
    assert_eq!(disabled.status(), StatusCode::NOT_IMPLEMENTED);
}
