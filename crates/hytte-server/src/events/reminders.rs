use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use sqlx::{SqliteConnection, SqlitePool, types};

use super::{EventId, require_event};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::projects::ProjectRole;
use crate::reminders::Reminders;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(replace, reset))
}

#[utoipa::path(
    put,
    path = "/events/{id}/reminders",
    request_body = Reminders,
    responses((status = 204)),
)]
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

#[utoipa::path(delete, path = "/events/{id}/reminders", responses((status = 204)))]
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
