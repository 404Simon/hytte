use std::path::Path;

use reqwest::header::SET_COOKIE;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::{Connection, SqliteConnection};

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

#[test]
fn logs_in_the_first_admin() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));

    let response = server.login("Ada@Example.org", PASSWORD);

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response.json().unwrap();
    assert_eq!(body["user"]["email"], EMAIL);
    assert_eq!(body["user"]["name"], "ada");
    assert_eq!(body["user"]["role"], "admin");
    let user: Value = server.me(body["token"].as_str().unwrap()).json().unwrap();
    assert_eq!(user, body["user"]);
}

#[test]
fn rejects_wrong_credentials() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));

    for (email, password) in [(EMAIL, "wrong horse"), ("bob@example.org", PASSWORD)] {
        assert_eq!(
            server.login(email, password).status(),
            StatusCode::UNAUTHORIZED
        );
    }
    let anonymous = server.request(Method::GET, "/auth/me").send().unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(server.me("invented").status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn logs_out_one_session() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let (phone, laptop) = (server.token(EMAIL, PASSWORD), server.token(EMAIL, PASSWORD));

    let response = server
        .request(Method::POST, "/auth/logout")
        .bearer_auth(&phone)
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(server.me(&phone).status(), StatusCode::UNAUTHORIZED);
    assert_eq!(server.me(&laptop).status(), StatusCode::OK);
}

#[test]
fn browsers_get_their_session_as_a_cookie() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));

    let response = server
        .request(Method::POST, "/auth/login")
        .header("x-session", "cookie")
        .json(&json!({ "email": EMAIL, "password": PASSWORD }))
        .send()
        .unwrap();

    let cookie = response.headers()[SET_COOKIE].to_str().unwrap().to_owned();
    let (cookie, attributes) = cookie.split_once("; ").unwrap();
    assert_eq!(
        attributes,
        "Path=/; Max-Age=34560000; Secure; HttpOnly; SameSite=Strict"
    );
    let body: Value = response.json().unwrap();
    assert_eq!(body.get("token"), None);

    let send = |method, path| {
        server
            .request(method, path)
            .header("cookie", &format!("theme=dark; {cookie}"))
            .send()
            .unwrap()
    };
    assert_eq!(
        send(Method::GET, "/auth/me").json::<Value>().unwrap(),
        body["user"]
    );

    let logout = send(Method::POST, "/auth/logout");
    assert_eq!(
        logout.headers()[SET_COOKIE],
        "__Host-session=; Path=/; Max-Age=0; Secure; HttpOnly; SameSite=Strict"
    );
    assert_eq!(
        send(Method::GET, "/auth/me").status(),
        StatusCode::UNAUTHORIZED
    );
}

#[test]
fn keeps_accounts_and_sessions_across_restarts() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let token = server.token(EMAIL, PASSWORD);
    server.terminate();

    let server = Server::start(
        command_with_admin(dir.path()).env("HYTTE_ADMIN_PASSWORD", "another password"),
    );

    assert_eq!(server.me(&token).status(), StatusCode::OK);
    assert_eq!(server.login(EMAIL, PASSWORD).status(), StatusCode::OK);
    assert_eq!(
        server.login(EMAIL, "another password").status(),
        StatusCode::UNAUTHORIZED
    );
}

#[test]
fn changing_the_password_ends_other_sessions() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let (phone, laptop) = (server.token(EMAIL, PASSWORD), server.token(EMAIL, PASSWORD));
    let bob = server.add_member(&phone, "bob@example.org", "battery staple");
    let bobs = server.token("bob@example.org", "battery staple");
    let change = |current: &str, new: &str| {
        server
            .request(Method::POST, "/auth/password")
            .bearer_auth(&phone)
            .json(&json!({ "currentPassword": current, "newPassword": new }))
            .send()
            .unwrap()
            .status()
    };

    assert_eq!(
        change("wrong horse", "a new password"),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        change(PASSWORD, "too short"),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(server.me(&laptop).status(), StatusCode::OK);

    assert_eq!(change(PASSWORD, "a new password"), StatusCode::NO_CONTENT);

    assert_eq!(server.me(&phone).status(), StatusCode::OK);
    assert_eq!(server.me(&laptop).status(), StatusCode::UNAUTHORIZED);
    assert_eq!(server.me(&bobs).json::<Value>().unwrap(), bob);
    assert_eq!(
        server.login(EMAIL, PASSWORD).status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        server.login(EMAIL, "a new password").status(),
        StatusCode::OK
    );
}

#[test]
fn guessing_the_current_password_is_limited() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let token = server.token(EMAIL, PASSWORD);
    let guess = || {
        server
            .request(Method::POST, "/auth/password")
            .bearer_auth(&token)
            .json(&json!({ "currentPassword": "wrong horse", "newPassword": "a new password" }))
            .send()
            .unwrap()
            .status()
    };

    for _ in 0..5 {
        assert_eq!(guess(), StatusCode::FORBIDDEN);
    }

    assert_eq!(guess(), StatusCode::TOO_MANY_REQUESTS);
}

fn let_days_pass(data_dir: &Path, days: u32) {
    let database = format!("sqlite:{}", data_dir.join("hytte.db").display());
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let mut db = SqliteConnection::connect(&database).await.unwrap();
            sqlx::query("UPDATE sessions SET last_used_at = last_used_at - ? * 86400")
                .bind(days)
                .execute(&mut db)
                .await
                .unwrap();
        });
}

#[test]
fn a_session_ends_after_90_days_without_use() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let token = server.token(EMAIL, PASSWORD);

    for _ in 0..2 {
        let_days_pass(dir.path(), 89);
        assert_eq!(server.me(&token).status(), StatusCode::OK);
    }
    let_days_pass(dir.path(), 90);

    assert_eq!(server.me(&token).status(), StatusCode::UNAUTHORIZED);
}
