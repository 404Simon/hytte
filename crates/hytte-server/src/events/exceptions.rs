use std::collections::BTreeSet;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use hytte_core::{Date, Schedule, Span};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool, types};

use super::audience::{Audience, set_audience};
use super::edit::Edit;
use super::text::{Description, Location, Title};
use super::{EventId, load_schedule};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::{Change, Live};
use crate::error::ApiError;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(change, cancel))
        .routes(routes!(restore))
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Changes {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<Title>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Description>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<Span>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<Audience>,
}

impl Changes {
    fn or(self, earlier: Self) -> Self {
        Self {
            title: self.title.or(earlier.title),
            description: self.description.or(earlier.description),
            location: self.location.or(earlier.location),
            span: self.span.or(earlier.span),
            audience: self.audience.or(earlier.audience),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct EventException {
    pub date: Date,
    pub cancelled: bool,
    pub changes: Changes,
}

#[utoipa::path(
    patch,
    path = "/events/{id}/occurrences/{date}",
    request_body = Changes,
    responses((status = 204)),
)]
async fn change(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
    Json(mut changes): Json<Changes>,
) -> Result<StatusCode, ApiError> {
    let mut edit = Edit::open(&db, &session.user, id, Some(date)).await?;
    let earlier = load_changes(edit.db(), id, date).await?;
    let audience = changes.audience.take();
    save(edit.db(), id, date, false, changes.or(earlier)).await?;
    if let Some(audience) = audience {
        let project_id = edit.project_id;
        let invited_by = session.user.id;
        set_audience(edit.db(), id, Some(date), project_id, invited_by, audience).await?;
    }
    let change = Change::updated(edit.project_id, id);
    edit.save(&live, &[change]).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/events/{id}/occurrences/{date}", responses((status = 204)))]
async fn cancel(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
) -> Result<StatusCode, ApiError> {
    let mut edit = Edit::open(&db, &session.user, id, Some(date)).await?;
    let changes = load_changes(edit.db(), id, date).await?;
    save(edit.db(), id, date, true, changes).await?;
    let change = Change::updated(edit.project_id, id);
    edit.save(&live, &[change]).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/events/{id}/occurrences/{date}/restore", responses((status = 204)))]
async fn restore(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
) -> Result<StatusCode, ApiError> {
    let mut edit = Edit::open(&db, &session.user, id, Some(date)).await?;
    let date = date.to_string();
    let restored = sqlx::query!(
        "UPDATE event_exceptions SET cancelled_at = NULL
         WHERE event_id = ? AND date = ? AND cancelled_at IS NOT NULL",
        id,
        date
    )
    .execute(edit.db())
    .await?;
    if restored.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    let change = Change::updated(edit.project_id, id);
    edit.save(&live, &[change]).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn load_changes(
    db: &mut SqliteConnection,
    id: EventId,
    date: Date,
) -> Result<Changes, ApiError> {
    if !load_schedule(&mut *db, id).await?.repeats_on(date) {
        return Err(ApiError::NotFound);
    }
    let date = date.to_string();
    let exception = sqlx::query!(
        r#"SELECT cancelled_at IS NOT NULL AS "cancelled!: bool", changes AS "changes: types::Json<Changes>"
           FROM event_exceptions WHERE event_id = ? AND date = ?"#,
        id,
        date
    )
    .fetch_optional(db)
    .await?;
    match exception {
        None => Ok(Changes::default()),
        Some(exception) if exception.cancelled => Err(ApiError::NotFound),
        Some(exception) => Ok(exception.changes.0),
    }
}

pub async fn save(
    db: &mut SqliteConnection,
    id: EventId,
    date: Date,
    cancelled: bool,
    changes: Changes,
) -> sqlx::Result<()> {
    let date = date.to_string();
    let changes = types::Json(changes);
    sqlx::query!(
        "INSERT INTO event_exceptions (event_id, date, cancelled_at, changes)
         VALUES (?, ?, iif(?, unixepoch(), NULL), ?)
         ON CONFLICT DO UPDATE SET cancelled_at = excluded.cancelled_at, changes = excluded.changes",
        id,
        date,
        cancelled,
        changes
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn prune(
    db: &mut SqliteConnection,
    id: EventId,
    schedule: &Schedule,
) -> anyhow::Result<()> {
    let dates = sqlx::query_scalar!(
        "SELECT date FROM event_exceptions WHERE event_id = ?1
         UNION SELECT date FROM event_answers WHERE event_id = ?1 AND date <> ''",
        id
    )
    .fetch_all(&mut *db)
    .await?;
    let dates = dates
        .iter()
        .map(|date| date.parse())
        .collect::<Result<BTreeSet<Date>, _>>()?;
    let kept = schedule.repeats_on_any(dates.clone());
    for date in dates.difference(&kept) {
        let date = date.to_string();
        sqlx::query!(
            "DELETE FROM event_exceptions WHERE event_id = ? AND date = ?",
            id,
            date
        )
        .execute(&mut *db)
        .await?;
        sqlx::query!(
            "DELETE FROM event_answers WHERE event_id = ? AND date = ?",
            id,
            date
        )
        .execute(&mut *db)
        .await?;
        sqlx::query!(
            "DELETE FROM event_participants WHERE event_id = ? AND date = ?",
            id,
            date
        )
        .execute(&mut *db)
        .await?;
    }
    Ok(())
}

pub async fn move_from(
    db: &mut SqliteConnection,
    id: EventId,
    date: Date,
    new_id: EventId,
) -> sqlx::Result<()> {
    let date = date.to_string();
    sqlx::query!(
        "UPDATE event_exceptions SET event_id = ? WHERE event_id = ? AND date >= ?",
        new_id,
        id,
        date
    )
    .execute(db)
    .await?;
    Ok(())
}
