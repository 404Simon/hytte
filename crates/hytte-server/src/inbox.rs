use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::Live;
use crate::error::ApiError;
use crate::events::{self, EventInvite};
use crate::news::{self, News, NewsId};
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
        event_invites: events::unanswered_invites(&mut snapshot, session.user.id).await?,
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
