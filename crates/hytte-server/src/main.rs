mod app;
mod auth;
mod backup;
mod calendars;
mod changes;
mod client_network;
mod config;
mod db;
mod error;
mod events;
mod feed;
mod inbox;
mod invites;
mod language;
mod mail;
mod monitoring;
mod networks;
mod news;
mod projects;
mod public_url;
mod push;
mod reminders;
mod secrets;
mod settings;
mod shutdown;
mod sidebar;
mod subscriptions;
mod trash;
mod users;
mod web;
mod web_client;

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Context;
use tokio::net::TcpListener;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::app::AppState;
use crate::auth::limit::Limiter;
use crate::changes::Live;
use crate::config::Config;
use crate::mail::Mailer;
use crate::monitoring::CountLogs;
use crate::push::Push;
use crate::secrets::Secrets;
use crate::subscriptions::Google;
use crate::web_client::WebClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("openapi") {
        println!("{}", app::openapi().to_pretty_json()?);
        return Ok(());
    }
    let config = Config::from_env()?;
    tracing_subscriber::registry()
        .with(config.log)
        .with(tracing_subscriber::fmt::layer())
        .with(CountLogs)
        .init();
    let shutdown = shutdown::signal()?;
    let db = db::open(&config.data_dir).await?;
    if let Some(address) = config.metrics_bind {
        monitoring::serve(address, db.clone(), config.data_dir.clone()).await?;
    }
    users::ensure_admin(&db, config.first_admin).await?;
    tokio::spawn(trash::purge_hourly(db.clone()));
    let listener = TcpListener::bind(config.bind)
        .await
        .with_context(|| format!("bind {}", config.bind))?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    let live = Live::new();
    let web_client = WebClient::new(config.calendar_networks)?;
    tokio::spawn(subscriptions::refresh_hourly(
        db.clone(),
        live.clone(),
        web_client.clone(),
    ));
    let secrets = Secrets::open(&config.data_dir)?;
    let google = Google::new(config.google, db.clone(), secrets)?;
    tokio::spawn(subscriptions::sync_google(
        db.clone(),
        live.clone(),
        google.clone(),
    ));
    let push = Push::new(web_client.clone(), &config.data_dir)?;
    tokio::spawn(backup::run_nightly(db.clone(), config.data_dir));
    tokio::spawn(push::send_reminders(db.clone(), push.clone()));
    let state = AppState {
        db,
        live: live.clone(),
        limiter: Arc::new(Limiter::default()),
        mailer: config.mail.map(Mailer::new).map(Arc::new),
        trusted_proxies: Arc::new(config.trusted_proxies),
        web_client,
        google,
        push,
    };
    let service =
        app::router(state, &config.web_dir).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, service)
        .with_graceful_shutdown(async move {
            shutdown.await;
            live.shut_down();
        })
        .await?;
    Ok(())
}
