use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use hytte_core::Date;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};

use super::audience::{date_key, is_for};
use super::{EventId, exceptions, news, require_event, unsent};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::projects::ProjectRole;
use crate::users::{User, UserId};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(answer, withdraw))
        .routes(routes!(answer_occurrence, withdraw_from_occurrence))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Answer {
    Yes,
    No,
    Maybe,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all(serialize = "camelCase"))]
#[schema(rename_all = "camelCase")]
pub struct GivenAnswer {
    user_id: UserId,
    date: Option<Date>,
    answer: Answer,
}

#[derive(Deserialize, ToSchema)]
struct GiveAnswer {
    answer: Answer,
}

#[utoipa::path(
    put,
    path = "/events/{id}/answer",
    request_body = GiveAnswer,
    responses((status = 204)),
)]
async fn answer(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
    Json(GiveAnswer { answer }): Json<GiveAnswer>,
) -> Result<StatusCode, ApiError> {
    save_answer(&db, &live, &session.user, id, None, Some(answer)).await
}

#[utoipa::path(delete, path = "/events/{id}/answer", responses((status = 204)))]
async fn withdraw(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
) -> Result<StatusCode, ApiError> {
    save_answer(&db, &live, &session.user, id, None, None).await
}

#[utoipa::path(
    put,
    path = "/events/{id}/occurrences/{date}/answer",
    request_body = GiveAnswer,
    responses((status = 204)),
)]
async fn answer_occurrence(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
    Json(GiveAnswer { answer }): Json<GiveAnswer>,
) -> Result<StatusCode, ApiError> {
    save_answer(&db, &live, &session.user, id, Some(date), Some(answer)).await
}

#[utoipa::path(delete, path = "/events/{id}/occurrences/{date}/answer", responses((status = 204)))]
async fn withdraw_from_occurrence(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
) -> Result<StatusCode, ApiError> {
    save_answer(&db, &live, &session.user, id, Some(date), None).await
}

async fn save_answer(
    db: &SqlitePool,
    live: &Live,
    user: &User,
    id: EventId,
    date: Option<Date>,
    answer: Option<Answer>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(db).await?;
    let project_id = require_event(&mut *tx, id, user, ProjectRole::Viewer).await?;
    if let Some(date) = date {
        exceptions::load_changes(&mut tx, id, date).await?;
    }
    let date = date_key(date);
    if !is_for(&mut tx, id, &date, user.id).await? {
        return Err(ApiError::Forbidden);
    }
    let changed = match answer {
        Some(answer) => sqlx::query!(
            "INSERT OR REPLACE INTO event_answers (event_id, user_id, date, answer)
                 VALUES (?, ?, ?, ?)",
            id,
            user.id,
            date,
            answer
        ),
        None => sqlx::query!(
            "DELETE FROM event_answers WHERE event_id = ? AND user_id = ? AND date = ?",
            id,
            user.id,
            date
        ),
    }
    .execute(&mut *tx)
    .await?;
    if changed.rows_affected() > 0 {
        news::record_answer(&mut tx, project_id, id, &date, user.id, answer).await?;
        unsent::mark_answer(&mut tx, id).await?;
    }
    live.commit(tx, &[Change::updated(project_id, id)]).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn has_declined(
    db: &mut SqliteConnection,
    id: EventId,
    date: &str,
    user_id: UserId,
) -> sqlx::Result<bool> {
    let answer = sqlx::query_scalar!(
        r#"SELECT answer AS "answer: Answer" FROM event_answers
           WHERE event_id = ? AND user_id = ? AND date IN ('', ?) ORDER BY date DESC LIMIT 1"#,
        id,
        user_id,
        date
    )
    .fetch_optional(db)
    .await?;
    Ok(answer == Some(Answer::No))
}

pub async fn remove_unasked(db: &mut SqliteConnection, id: EventId) -> sqlx::Result<()> {
    let answers = sqlx::query!(
        r#"SELECT user_id AS "user_id: UserId", date FROM event_answers WHERE event_id = ?"#,
        id
    )
    .fetch_all(&mut *db)
    .await?;
    for answer in answers {
        if !is_for(&mut *db, id, &answer.date, answer.user_id).await? {
            sqlx::query!(
                "DELETE FROM event_answers WHERE event_id = ? AND user_id = ? AND date = ?",
                id,
                answer.user_id,
                answer.date
            )
            .execute(&mut *db)
            .await?;
        }
    }
    Ok(())
}

pub async fn copy(
    db: &mut SqliteConnection,
    id: EventId,
    date: Date,
    new_id: EventId,
) -> sqlx::Result<()> {
    let date = date.to_string();
    sqlx::query!(
        "INSERT INTO event_answers (event_id, user_id, date, answer)
         SELECT ?, user_id, date, answer FROM event_answers WHERE event_id = ? AND date = ''",
        new_id,
        id
    )
    .execute(&mut *db)
    .await?;
    sqlx::query!(
        "UPDATE event_answers SET event_id = ? WHERE event_id = ? AND date >= ?",
        new_id,
        id,
        date
    )
    .execute(db)
    .await?;
    Ok(())
}
