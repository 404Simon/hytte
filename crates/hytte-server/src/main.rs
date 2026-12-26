mod app;
mod auth;
mod config;
mod db;
mod error;
mod shutdown;
mod users;

use anyhow::Context;
use tokio::net::TcpListener;

use crate::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::from_env()?;
    tracing_subscriber::fmt().with_env_filter(config.log).init();
    let shutdown = shutdown::signal()?;
    let db = db::open(&config.data_dir).await?;
    users::ensure_admin(&db, config.first_admin).await?;
    let listener = TcpListener::bind(config.bind)
        .await
        .with_context(|| format!("bind {}", config.bind))?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app::router(db))
        .with_graceful_shutdown(shutdown)
        .await?;
    Ok(())
}
