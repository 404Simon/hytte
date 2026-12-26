use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::put;
use axum::{Json, Router};
use sqlx::{SqliteConnection, SqlitePool, types};

use super::{EventId, require_event};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::projects::ProjectRole;
use crate::reminders::Reminders;

pub fn router() -> Router<AppState> {
    Router::new().route("/events/{id}/reminders", put(replace).delete(reset))
}

async fn replace(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
    Json(reminders): Json<Reminders>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let project_id = require_event(&mut *tx, id, &session.user, ProjectRole::Viewer).await?;
    let reminders = types::Json(reminders);
    sqlx::query!(
        "INSERT OR REPLACE INTO event_reminders (event_id, user_id, reminders) VALUES (?, ?, ?)",
        id,
        session.user.id,
        reminders
    )
    .execute(&mut *tx)
    .await?;
    live.commit(tx, &[Change::updated(project_id, id)]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reset(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let project_id = require_event(&mut *tx, id, &session.user, ProjectRole::Viewer).await?;
    sqlx::query!(
        "DELETE FROM event_reminders WHERE event_id = ? AND user_id = ?",
        id,
        session.user.id
    )
    .execute(&mut *tx)
    .await?;
    live.commit(tx, &[Change::updated(project_id, id)]).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn copy(db: &mut SqliteConnection, id: EventId, new_id: EventId) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO event_reminders (event_id, user_id, reminders)
         SELECT ?, user_id, reminders FROM event_reminders WHERE event_id = ?",
        new_id,
        id
    )
    .execute(db)
    .await?;
    Ok(())
}
