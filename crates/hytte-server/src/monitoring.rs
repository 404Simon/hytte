use std::fmt::Display;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::Context;
use axum::Router;
use axum::extract::{MatchedPath, Request};
use axum::http::header::{CONTENT_TYPE, USER_AGENT};
use axum::http::{HeaderMap, Method};
use axum::middleware::Next;
use axum::response::Response;
use axum::routing::get;
use metrics::{Gauge, counter, gauge, histogram};
use metrics_exporter_prometheus::PrometheusBuilder;
use sqlx::SqlitePool;
use tokio::net::TcpListener;
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context as LayerContext, Layer};

use crate::error::ApiError;
use crate::{backup, db};

const SECONDS: [f64; 16] = [
    0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 20.0, 30.0, 60.0,
];
const UPKEEP_EVERY: Duration = Duration::from_secs(5);

pub async fn serve(address: SocketAddr, db: SqlitePool, data_dir: PathBuf) -> anyhow::Result<()> {
    let recorder = PrometheusBuilder::new()
        .set_buckets(&SECONDS)?
        .install_recorder()?;
    gauge!("hytte_build_info", "version" => env!("CARGO_PKG_VERSION")).set(1);
    for client in [Client::Web, Client::App] {
        client.connections().set(0);
    }
    let upkeep = recorder.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(UPKEEP_EVERY).await;
            upkeep.run_upkeep();
        }
    });
    let show = async move || {
        collect(&db, &data_dir).await?;
        let kind = [(CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")];
        Ok::<_, ApiError>((kind, recorder.render()))
    };
    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("bind {address}"))?;
    tracing::info!("metrics on http://{}/metrics", listener.local_addr()?);
    let router = Router::new().route("/metrics", get(show));
    tokio::spawn(axum::serve(listener, router).into_future());
    Ok(())
}

async fn collect(db: &SqlitePool, data_dir: &Path) -> anyhow::Result<()> {
    collect_content(db).await?;
    collect_storage(data_dir).await?;
    metrics_process::Collector::default().collect();
    Ok(())
}

async fn collect_content(db: &SqlitePool) -> sqlx::Result<()> {
    let content = sqlx::query!(
        r#"WITH sources AS (
             SELECT subscriptions.id, failed, unreadable, expired
             FROM subscriptions
             LEFT JOIN google_calendars ON subscription_id = subscriptions.id
             LEFT JOIN google_accounts ON google_accounts.id = account_id
           ),
           calendar_events AS (
             SELECT sources.id AS source, expired
             FROM live_events
             JOIN calendars ON calendars.id = calendar_id
             LEFT JOIN sources ON sources.id = subscription_id
           ),
           recent_users AS (
             SELECT user_id, max(last_used_at) AS last_used_at FROM sessions GROUP BY user_id
           )
           SELECT
             (SELECT count(*) FROM users) AS "users!: i64",
             (SELECT count(*) FROM recent_users
              WHERE last_used_at > unixepoch('now', '-7 days')) AS "weekly_users!: i64",
             (SELECT count(*) FROM recent_users
              WHERE last_used_at > unixepoch('now', '-30 days')) AS "monthly_users!: i64",
             (SELECT count(*) FROM projects WHERE personal_of IS NULL) AS "projects!: i64",
             (SELECT count(*) FROM push_devices) AS "push_devices!: i64",
             (SELECT count(*) FROM calendar_events WHERE source IS NULL) AS "own_events!: i64",
             (SELECT count(*) FROM calendar_events
              WHERE source IS NOT NULL AND expired IS NULL) AS "ics_events!: i64",
             (SELECT count(*) FROM calendar_events
              WHERE expired IS NOT NULL) AS "google_events!: i64",
             (SELECT count(*) FROM sources
              WHERE expired IS NULL AND NOT failed) AS "ics_synced!: i64",
             (SELECT count(*) FROM sources
              WHERE expired IS NULL AND failed) AS "ics_failed!: i64",
             (SELECT count(*) FROM sources
              WHERE expired = 0 AND NOT failed) AS "google_synced!: i64",
             (SELECT count(*) FROM sources
              WHERE expired = 0 AND failed) AS "google_failed!: i64",
             (SELECT count(*) FROM sources WHERE expired = 1) AS "google_expired!: i64",
             (SELECT coalesce(sum(unreadable), 0) FROM sources) AS "unreadable!: i64",
             (SELECT count(*) FROM unsent_removals)
               + (SELECT count(*) FROM imported_events WHERE unsent > 0) AS "unsent!: i64""#
    )
    .fetch_one(db)
    .await?;
    set(&gauge!("hytte_users"), content.users);
    for (period, users) in [
        ("week", content.weekly_users),
        ("month", content.monthly_users),
    ] {
        set(&gauge!("hytte_active_users", "period" => period), users);
    }
    set(&gauge!("hytte_projects"), content.projects);
    set(&gauge!("hytte_push_devices"), content.push_devices);
    for (source, events) in [
        ("hytte", content.own_events),
        ("ics", content.ics_events),
        ("google", content.google_events),
    ] {
        set(&gauge!("hytte_events", "source" => source), events);
    }
    for (source, state, calendars) in [
        ("ics", "synced", content.ics_synced),
        ("ics", "failed", content.ics_failed),
        ("google", "synced", content.google_synced),
        ("google", "failed", content.google_failed),
        ("google", "login_expired", content.google_expired),
    ] {
        let subscriptions = gauge!("hytte_subscriptions", "source" => source, "state" => state);
        set(&subscriptions, calendars);
    }
    set(&gauge!("hytte_unreadable_events"), content.unreadable);
    set(&gauge!("hytte_unsent_changes"), content.unsent);
    Ok(())
}

async fn collect_storage(data_dir: &Path) -> anyhow::Result<()> {
    for (part, file) in [
        ("data", db::FILE.to_owned()),
        ("wal", format!("{}-wal", db::FILE)),
    ] {
        let file = tokio::fs::metadata(data_dir.join(file)).await;
        let size = file.map_or(0, |file| file.len());
        set(&gauge!("hytte_database_bytes", "part" => part), size);
    }
    let disk = rustix::fs::statvfs(data_dir)?;
    let free = disk.f_bavail * disk.f_frsize;
    set(&gauge!("hytte_disk_free_bytes"), free);
    let size = disk.f_blocks * disk.f_frsize;
    set(&gauge!("hytte_disk_size_bytes"), size);
    if let Ok(backup) = tokio::fs::metadata(backup::file(data_dir)).await {
        gauge!("hytte_last_backup_timestamp_seconds").set(unix_seconds(backup.modified()?));
    }
    Ok(())
}

#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "Prometheus stores every value as a float"
)]
fn set(gauge: &Gauge, value: impl Into<i128>) {
    gauge.set(value.into() as f64);
}

fn unix_seconds(time: SystemTime) -> f64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

pub async fn track_request(request: Request, next: Next) -> Response {
    let start = Instant::now();
    let method = known_method(request.method());
    let route = route(&request);
    let response = next.run(request).await;
    let status = response.status().as_str().to_owned();
    counter!("hytte_http_requests_total", "route" => route.clone(), "method" => method, "status" => status)
        .increment(1);
    histogram!("hytte_http_request_duration_seconds", "route" => route, "method" => method)
        .record(start.elapsed());
    response
}

const fn known_method(method: &Method) -> &'static str {
    match *method {
        Method::GET => "GET",
        Method::HEAD => "HEAD",
        Method::POST => "POST",
        Method::PUT => "PUT",
        Method::PATCH => "PATCH",
        Method::DELETE => "DELETE",
        _ => "other",
    }
}

fn route(request: &Request) -> String {
    let matched = request.extensions().get::<MatchedPath>();
    let api = matched.and_then(|path| path.as_str().strip_prefix("/api/v1"));
    match api {
        Some(route) => route.to_owned(),
        None if request.uri().path().starts_with("/api/") => "unknown".to_owned(),
        None => "web".to_owned(),
    }
}

pub async fn request<T, E>(
    service: &'static str,
    request: impl Future<Output = Result<T, E>>,
) -> Result<T, E> {
    let start = Instant::now();
    let result = request.await;
    histogram!(
        "hytte_outgoing_request_duration_seconds",
        "service" => service,
        "outcome" => outcome(&result)
    )
    .record(start.elapsed());
    result
}

pub async fn task<E: Display>(name: &'static str, work: impl Future<Output = Result<(), E>>) {
    let start = Instant::now();
    let result = work.await;
    histogram!("hytte_task_duration_seconds", "task" => name, "outcome" => outcome(&result))
        .record(start.elapsed());
    match result {
        Ok(()) => gauge!("hytte_task_last_success_timestamp_seconds", "task" => name)
            .set(unix_seconds(SystemTime::now())),
        Err(error) => tracing::error!("{name} failed: {error:#}"),
    }
}

const fn outcome<T, E>(result: &Result<T, E>) -> &'static str {
    if result.is_ok() { "ok" } else { "error" }
}

#[derive(Clone, Copy)]
enum Client {
    Web,
    App,
}

impl Client {
    fn connections(self) -> Gauge {
        let client = match self {
            Self::Web => "web",
            Self::App => "app",
        };
        gauge!("hytte_live_connections", "client" => client)
    }
}

pub struct LiveConnection(Client);

impl LiveConnection {
    pub fn open(headers: &HeaderMap) -> Self {
        let is_app = headers
            .get(USER_AGENT)
            .is_some_and(|agent| agent.as_bytes().starts_with(b"Hytte/"));
        let client = if is_app { Client::App } else { Client::Web };
        client.connections().increment(1);
        Self(client)
    }
}

impl Drop for LiveConnection {
    fn drop(&mut self) {
        self.0.connections().decrement(1);
    }
}

pub struct CountLogs;

impl<S: Subscriber> Layer<S> for CountLogs {
    fn on_event(&self, event: &Event<'_>, _: LayerContext<'_, S>) {
        let level = match *event.metadata().level() {
            Level::ERROR => "error",
            Level::WARN => "warn",
            _ => return,
        };
        let module = event.metadata().target();
        counter!("hytte_log_messages_total", "level" => level, "module" => module).increment(1);
    }
}
