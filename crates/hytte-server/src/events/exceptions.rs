use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{patch, post};
use axum::{Json, Router};
use hytte_core::{Date, Schedule, Span};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool, types};

use super::people::{self, Audience};
use super::text::{Description, Location, Title};
use super::{EventId, load_schedule, require_event};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::{Item, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::inbox::Watch;
use crate::projects::ProjectRole;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/events/{id}/occurrences/{date}",
            patch(change).delete(cancel),
        )
        .route("/events/{id}/occurrences/{date}/restore", post(restore))
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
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

#[derive(Debug, Serialize, Deserialize)]
pub struct EventException {
    pub date: Date,
    pub cancelled: bool,
    pub changes: Changes,
}

async fn change(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
    Json(mut changes): Json<Changes>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let project_id = require_event(&mut *tx, id, &session.user, ProjectRole::Editor).await?;
    let earlier = load_changes(&mut tx, id, date).await?;
    let audience = changes.audience.take();
    let watch = Watch::start(&mut tx, project_id, id, Some(date)).await?;
    save(&mut tx, id, date, false, changes.or(earlier)).await?;
    if let Some(audience) = audience {
        people::set_audience(
            &mut tx,
            id,
            Some(date),
            project_id,
            session.user.id,
            audience,
        )
        .await?;
    }
    watch.finish(&mut tx, session.user.id).await?;
    live.commit(tx, &[(project_id, Item::Event(id))]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn cancel(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let project_id = require_event(&mut *tx, id, &session.user, ProjectRole::Editor).await?;
    let changes = load_changes(&mut tx, id, date).await?;
    let watch = Watch::start(&mut tx, project_id, id, Some(date)).await?;
    save(&mut tx, id, date, true, changes).await?;
    watch.finish(&mut tx, session.user.id).await?;
    live.commit(tx, &[(project_id, Item::Event(id))]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn restore(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let project_id = require_event(&mut *tx, id, &session.user, ProjectRole::Editor).await?;
    let watch = Watch::start(&mut tx, project_id, id, Some(date)).await?;
    let date = date.to_string();
    let restored = sqlx::query!(
        "UPDATE event_exceptions SET cancelled_at = NULL
         WHERE event_id = ? AND date = ? AND cancelled_at IS NOT NULL",
        id,
        date
    )
    .execute(&mut *tx)
    .await?;
    if restored.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    watch.finish(&mut tx, session.user.id).await?;
    live.commit(tx, &[(project_id, Item::Event(id))]).await?;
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

async fn save(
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
    for date in dates {
        if !schedule.repeats_on(date.parse()?) {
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
