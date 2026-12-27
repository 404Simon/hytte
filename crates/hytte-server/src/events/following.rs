use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use hytte_core::Date;
use serde::Deserialize;
use sqlx::SqlitePool;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::edit::Edit;
use super::{
    ChangeEvent, EventId, answers, audience, exceptions, extras, load_schedule, news, reminders,
    require_event, set_schedule,
};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::projects::ProjectRole;
use crate::users::User;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(change, remove))
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ChangeFollowing {
    new_id: EventId,
    changes: ChangeEvent,
}

#[derive(Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
struct RemoveFollowing {
    new_id: EventId,
}

#[utoipa::path(
    patch,
    path = "/events/{id}/following/{date}",
    request_body = ChangeFollowing,
    responses((status = 204)),
)]
async fn change(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
    Json(ChangeFollowing { new_id, changes }): Json<ChangeFollowing>,
) -> Result<StatusCode, ApiError> {
    let mut edit = split(&db, &session.user, id, date, new_id).await?;
    let mut updates = vec![Change::updated(edit.project_id, id)];
    updates.extend(changes.apply(&mut edit, &session.user, new_id).await?);
    edit.save(&live, &updates).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/events/{id}/following/{date}",
    params(RemoveFollowing),
    responses((status = 204)),
)]
async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
    Query(RemoveFollowing { new_id }): Query<RemoveFollowing>,
) -> Result<StatusCode, ApiError> {
    let mut edit = split(&db, &session.user, id, date, new_id).await?;
    let changed = Change::updated(edit.project_id, id);
    let removed = super::delete(&mut edit, new_id).await?;
    edit.save(&live, &[changed, removed]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn split(
    db: &SqlitePool,
    user: &User,
    id: EventId,
    date: Date,
    new_id: EventId,
) -> Result<Edit, ApiError> {
    let mut tx = begin_write(db).await?;
    let project_id = require_event(&mut *tx, id, user, ProjectRole::Editor).await?;
    let (first, second) = load_schedule(&mut *tx, id)
        .await?
        .split(date)
        .ok_or(ApiError::NotFound)?;
    let copied = sqlx::query!(
        "INSERT INTO events
           (id, calendar_id, title, description, location, schedule, first_day, last_day,
            for_everyone, created_by)
         SELECT ?, calendar_id, title, description, location, schedule, first_day, last_day,
                for_everyone, created_by
         FROM events WHERE id = ? ON CONFLICT DO NOTHING",
        new_id,
        id
    )
    .execute(&mut *tx)
    .await?;
    if copied.rows_affected() == 0 {
        return Err(ApiError::Conflict);
    }
    exceptions::move_from(&mut tx, id, date, new_id).await?;
    audience::copy(&mut tx, id, date, new_id).await?;
    answers::copy(&mut tx, id, date, new_id).await?;
    news::move_from(&mut tx, id, date, new_id).await?;
    reminders::copy(&mut tx, id, new_id).await?;
    extras::copy(&mut tx, id, new_id).await?;
    set_schedule(&mut tx, id, first).await?;
    set_schedule(&mut tx, new_id, second).await?;
    Edit::start(tx, project_id, user, new_id, None).await
}
