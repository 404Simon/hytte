mod invites;
mod news;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use hytte_core::Date;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteExecutor, SqlitePool};

use self::invites::EventInvite;
use self::news::{News, NewsId};
pub use self::news::{Watch, move_from, purge_read, record_answer};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::Live;
use crate::error::ApiError;
use crate::projects::invites::{ReceivedInvite, received_by};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/inbox", get(show))
        .route("/inbox/read", post(mark_read))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Inbox {
    project_invites: Vec<ReceivedInvite>,
    event_invites: Vec<EventInvite>,
    news: Vec<News>,
}

#[derive(Deserialize)]
struct MarkRead {
    until: NewsId,
}

async fn show(session: Session, State(db): State<SqlitePool>) -> Result<Json<Inbox>, ApiError> {
    let mut snapshot = db.begin().await?;
    Ok(Json(Inbox {
        project_invites: received_by(&mut *snapshot, session.user.id).await?,
        event_invites: invites::unanswered_by(&mut snapshot, session.user.id).await?,
        news: news::list(&mut *snapshot, session.user.id).await?,
    }))
}

async fn mark_read(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Json(MarkRead { until }): Json<MarkRead>,
) -> Result<StatusCode, ApiError> {
    news::mark_read(&db, session.user.id, until).await?;
    live.inbox_changed(session.user.id);
    Ok(StatusCode::NO_CONTENT)
}

async fn yesterday(db: impl SqliteExecutor<'_>) -> anyhow::Result<Date> {
    let date = sqlx::query_scalar!(r#"SELECT date('now', '-1 day') AS "date!: String""#)
        .fetch_one(db)
        .await?;
    Ok(date.parse()?)
}
