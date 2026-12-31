use reqwest::{Method, StatusCode};

use crate::server::{Server, command, command_with_admin};

#[test]
fn answers_health_checks_until_terminated() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));

    let response = server.request(Method::GET, "/healthz").send().unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(server.terminate().success());
}

#[test]
fn refuses_to_start_with_invalid_settings() {
    for (name, value) in [
        ("HYTTE_BIND", "nowhere"),
        ("HYTTE_METRICS_BIND", "nowhere"),
        ("HYTTE_LOG", "hytte=loud"),
        ("HYTTE_TRUSTED_PROXIES", "proxy"),
        ("HYTTE_SMTP_URL", "mail.example.org"),
        ("HYTTE_MAIL_FROM", "Hytte"),
        ("HYTTE_PUBLIC_URL", "hytte.example.org"),
        ("HYTTE_ADMIN_EMAIL", "ada"),
        ("HYTTE_ADMIN_PASSWORD", "too short"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let output = command_with_admin(dir.path())
            .env(name, value)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{name}={value}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(name), "{error}");
    }
}

#[test]
fn refuses_the_first_start_without_an_admin() {
    let dir = tempfile::tempdir().unwrap();

    assert!(!command(dir.path()).output().unwrap().status.success());

    assert!(
        Server::start(&mut command_with_admin(dir.path()))
            .terminate()
            .success()
    );
    assert!(
        Server::start(&mut command(dir.path()))
            .terminate()
            .success()
    );
}
