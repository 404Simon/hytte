use reqwest::blocking::Client;
use reqwest::{Method, StatusCode};

use crate::band::{Band, eventually};
use crate::feed::Feed;
use crate::server::{EMAIL, Server, command_with_admin};
use crate::subscriptions::LECTURE;

#[track_caller]
fn assert_shows(metrics: &str, samples: &[&str]) {
    for sample in samples {
        assert!(
            metrics.lines().any(|line| line == *sample),
            "missing {sample} in:\n{metrics}"
        );
    }
}

#[test]
fn requests_are_counted_by_route() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let made_up = Method::from_bytes(b"MADEUP").unwrap();
    server.login(EMAIL, "wrong password");
    for path in ["/events/one/reminders", "/events/two/reminders"] {
        server.request(Method::PUT, path).send().unwrap();
    }
    for path in ["/api/v1/one", "/api/v1/two", "/projects/one"] {
        server.page(path).send().unwrap();
    }
    let health = format!("{}/api/v1/healthz", server.address());
    Client::new().request(made_up, health).send().unwrap();

    assert_shows(
        &server.metrics(),
        &[
            r#"hytte_http_requests_total{route="/auth/login",method="POST",status="401"} 1"#,
            r#"hytte_http_requests_total{route="/events/{id}/reminders",method="PUT",status="401"} 2"#,
            r#"hytte_http_requests_total{route="unknown",method="GET",status="404"} 2"#,
            r#"hytte_http_requests_total{route="/healthz",method="other",status="405"} 1"#,
            r#"hytte_http_requests_total{route="web",method="GET",status="404"} 1"#,
            r#"hytte_http_request_duration_seconds_count{route="/auth/login",method="POST"} 1"#,
        ],
    );
}

#[test]
fn the_public_address_has_no_metrics() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let api = server.page("/api/v1/metrics").send().unwrap();
    assert_eq!(api.status(), StatusCode::NOT_FOUND);
    let page = server.page("/metrics").send().unwrap().text().unwrap();
    assert!(!page.contains("hytte_"));
}

#[test]
fn metrics_show_what_is_stored_and_what_fails() {
    let mut band = Band::new();
    let feed = Feed::open(LECTURE);
    band.subscribed(&feed.address());
    band.calendar(&band.path, "Gigs");
    let backup = band.data_dir().join("backup");
    std::fs::create_dir(&backup).unwrap();
    std::fs::write(backup.join("hytte.db"), "").unwrap();
    let metrics = band.server.metrics();
    assert_shows(
        &metrics,
        &[
            "hytte_users 2",
            r#"hytte_active_users{period="week"} 2"#,
            "hytte_projects 1",
            r#"hytte_events{source="hytte"} 0"#,
            r#"hytte_events{source="ics"} 1"#,
            r#"hytte_subscriptions{source="ics",state="synced"} 1"#,
            r#"hytte_subscriptions{source="google",state="login_expired"} 0"#,
            r#"hytte_outgoing_request_duration_seconds_count{service="ics",outcome="ok"} 1"#,
        ],
    );
    for name in [
        "hytte_database_bytes",
        "hytte_disk_free_bytes",
        "hytte_last_backup_timestamp_seconds",
        "hytte_task_last_success_timestamp_seconds",
        "process_resident_memory_bytes",
    ] {
        assert!(metrics.contains(name), "missing {name} in:\n{metrics}");
    }

    feed.answer_with("500 Internal Server Error", "");
    band.restart();
    eventually(|| band.subscriptions(&band.owner)[0]["failed"] == true);
    assert_shows(
        &band.server.metrics(),
        &[
            r#"hytte_subscriptions{source="ics",state="synced"} 0"#,
            r#"hytte_subscriptions{source="ics",state="failed"} 1"#,
            r#"hytte_outgoing_request_duration_seconds_count{service="ics",outcome="error"} 1"#,
            r#"hytte_log_messages_total{level="warn",module="hytte_server::subscriptions::ics"} 1"#,
        ],
    );
}

#[test]
fn live_connections_are_counted_while_they_last() {
    let band = Band::new();
    let live = |client: &str, agent: &str| {
        let open = || {
            let request = band.server.request(Method::GET, "/live");
            let request = request.bearer_auth(&band.owner);
            request.header("user-agent", agent).send().unwrap()
        };
        let shows = |count: usize| {
            let sample = format!(r#"hytte_live_connections{{client="{client}"}} {count}"#);
            band.server.metrics().lines().any(|line| line == sample)
        };
        let connections = [open(), open()];
        assert!(shows(2));
        drop(connections);
        eventually(|| shows(0));
    };
    live("web", "Mozilla/5.0");
    live("app", "Hytte/1.0.0");
}
