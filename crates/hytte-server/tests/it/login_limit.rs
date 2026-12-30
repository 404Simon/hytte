use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::json;
use tempfile::TempDir;

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

fn start(trusted_proxies: &str) -> (Server, TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let server =
        Server::start(command_with_admin(dir.path()).env("HYTTE_TRUSTED_PROXIES", trusted_proxies));
    (server, dir)
}

fn login(server: &Server, forwarded_for: &str, password: &str) -> Response {
    server
        .request(Method::POST, "/auth/login")
        .header("X-Forwarded-For", forwarded_for)
        .json(&json!({ "email": EMAIL, "password": password }))
        .send()
        .unwrap()
}

fn fail(server: &Server, forwarded_for: &str) {
    let response = login(server, forwarded_for, "wrong horse");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn blocks_a_client_after_five_failures() {
    let (server, _dir) = start("127.0.0.1/32");
    for _ in 0..5 {
        fail(&server, "192.0.2.1");
    }

    let blocked = login(&server, "192.0.2.1", PASSWORD);

    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
    let seconds: u64 = blocked.headers()["Retry-After"]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=60).contains(&seconds), "{seconds}");
    let other = login(&server, "192.0.2.2", PASSWORD);
    assert_eq!(other.status(), StatusCode::OK);
}

#[test]
fn does_not_count_successful_logins() {
    let (server, _dir) = start("127.0.0.1/32");
    for _ in 0..4 {
        fail(&server, "192.0.2.1");
    }

    for _ in 0..3 {
        let response = login(&server, "192.0.2.1", PASSWORD);
        assert_eq!(response.status(), StatusCode::OK);
    }

    fail(&server, "192.0.2.1");
    let blocked = login(&server, "192.0.2.1", PASSWORD);
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[test]
fn a_client_cannot_pose_as_others() {
    for (trusted_proxies, headers) in [
        ("", ["192.0.2.1", "192.0.2.2"]),
        (
            "127.0.0.1/32",
            ["192.0.2.1, 192.0.2.9", "192.0.2.2, 192.0.2.9"],
        ),
        ("127.0.0.1/32", ["2001:db8::1", "2001:db8::2"]),
    ] {
        let (server, _dir) = start(trusted_proxies);
        for _ in 0..5 {
            fail(&server, headers[0]);
        }
        let response = login(&server, headers[1], PASSWORD);
        assert_eq!(
            response.status(),
            StatusCode::TOO_MANY_REQUESTS,
            "{headers:?}"
        );
    }
}

#[test]
fn guesses_from_elsewhere_do_not_lock_people_out_where_they_logged_in() {
    let (server, dir) = start("127.0.0.1/32");
    for home in ["198.51.100.1", "2001:db8:1:2::3"] {
        assert_eq!(login(&server, home, PASSWORD).status(), StatusCode::OK);
    }
    drop(server);
    let server =
        Server::start(command_with_admin(dir.path()).env("HYTTE_TRUSTED_PROXIES", "127.0.0.1/32"));
    for client in 1..=100 {
        fail(&server, &format!("192.0.2.{client}"));
    }

    for (client, status) in [
        ("198.51.100.1", StatusCode::OK),
        ("2001:db8:1:2::4", StatusCode::OK),
        ("198.51.100.2", StatusCode::TOO_MANY_REQUESTS),
    ] {
        assert_eq!(
            login(&server, client, PASSWORD).status(),
            status,
            "{client}"
        );
    }
    for _ in 0..5 {
        fail(&server, "198.51.100.1");
    }
    let blocked = login(&server, "198.51.100.1", PASSWORD);
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[test]
fn blocks_an_account_that_many_clients_guess() {
    let (server, _dir) = start("127.0.0.1/32");
    let admin = server.token(EMAIL, PASSWORD);
    server.add_member(&admin, "bob@example.org", PASSWORD);
    for client in 1..=100 {
        fail(&server, &format!("192.0.2.{client}"));
    }

    let blocked = login(&server, "198.51.100.1", PASSWORD);

    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        server.login("bob@example.org", PASSWORD).status(),
        StatusCode::OK
    );
    let changed = server
        .request(Method::POST, "/auth/password")
        .bearer_auth(&admin)
        .json(&json!({ "currentPassword": PASSWORD, "newPassword": "a new password" }))
        .send()
        .unwrap();
    assert_eq!(changed.status(), StatusCode::NO_CONTENT);
}
