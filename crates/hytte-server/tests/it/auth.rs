use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

fn login(server: &Server, email: &str, password: &str) -> Response {
    server
        .request(Method::POST, "/auth/login")
        .json(&json!({ "email": email, "password": password }))
        .send()
        .unwrap()
}

fn token(server: &Server) -> String {
    let body: Value = login(server, EMAIL, PASSWORD).json().unwrap();
    body["token"].as_str().unwrap().to_owned()
}

fn me(server: &Server, token: &str) -> Response {
    server
        .request(Method::GET, "/auth/me")
        .bearer_auth(token)
        .send()
        .unwrap()
}

#[test]
fn logs_in_the_first_admin() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));

    let response = login(&server, "Ada@Example.org", PASSWORD);

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response.json().unwrap();
    assert_eq!(body["user"]["email"], EMAIL);
    assert_eq!(body["user"]["name"], "ada");
    assert_eq!(body["user"]["role"], "admin");
    let user: Value = me(&server, body["token"].as_str().unwrap()).json().unwrap();
    assert_eq!(user, body["user"]);
}

#[test]
fn rejects_wrong_credentials() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));

    for (email, password) in [(EMAIL, "wrong horse"), ("bob@example.org", PASSWORD)] {
        assert_eq!(
            login(&server, email, password).status(),
            StatusCode::UNAUTHORIZED
        );
    }
    let anonymous = server.request(Method::GET, "/auth/me").send().unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(me(&server, "invented").status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn logs_out_one_session() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let (phone, laptop) = (token(&server), token(&server));

    let response = server
        .request(Method::POST, "/auth/logout")
        .bearer_auth(&phone)
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(me(&server, &phone).status(), StatusCode::UNAUTHORIZED);
    assert_eq!(me(&server, &laptop).status(), StatusCode::OK);
}

#[test]
fn keeps_accounts_and_sessions_across_restarts() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let token = token(&server);
    server.terminate();

    let server = Server::start(
        command_with_admin(dir.path()).env("HYTTE_ADMIN_PASSWORD", "another password"),
    );

    assert_eq!(me(&server, &token).status(), StatusCode::OK);
    assert_eq!(login(&server, EMAIL, PASSWORD).status(), StatusCode::OK);
    assert_eq!(
        login(&server, EMAIL, "another password").status(),
        StatusCode::UNAUTHORIZED
    );
}
