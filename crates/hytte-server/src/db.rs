use std::path::Path;

use anyhow::Context;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqliteSynchronous};
use sqlx::{SqlitePool, SqliteTransaction};

pub const FILE: &str = "hytte.db";

pub async fn open(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    std::fs::create_dir_all(data_dir).with_context(|| format!("create {}", data_dir.display()))?;
    let path = data_dir.join(FILE);
    let options = SqliteConnectOptions::new()
        .filename(&path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true);
    let db = SqlitePool::connect_with(options)
        .await
        .with_context(|| format!("open {}", path.display()))?;
    sqlx::migrate!().run(&db).await.context("run migrations")?;
    Ok(db)
}

pub async fn begin_write(db: &SqlitePool) -> sqlx::Result<SqliteTransaction<'static>> {
    db.begin_with("BEGIN IMMEDIATE").await
}
