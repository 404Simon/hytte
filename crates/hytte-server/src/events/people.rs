use std::collections::BTreeSet;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::put;
use axum::{Json, Router};
use hytte_core::Date;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};

use super::{EventId, exceptions, require_event};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::{Item, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::inbox;
use crate::projects::{ProjectId, ProjectRole};
use crate::users::{User, UserId};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/events/{id}/answer", put(answer).delete(withdraw))
        .route(
            "/events/{id}/occurrences/{date}/answer",
            put(answer_occurrence).delete(withdraw_from_occurrence),
        )
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Audience {
    #[default]
    Everyone,
    Chosen {
        members: BTreeSet<UserId>,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Answer {
    Yes,
    No,
    Maybe,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct GivenAnswer {
    user_id: UserId,
    date: Option<Date>,
    answer: Answer,
}

#[derive(Deserialize)]
struct GiveAnswer {
    answer: Answer,
}

async fn answer(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
    Json(GiveAnswer { answer }): Json<GiveAnswer>,
) -> Result<StatusCode, ApiError> {
    save_answer(&db, &live, &session.user, id, None, Some(answer)).await
}

async fn withdraw(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
) -> Result<StatusCode, ApiError> {
    save_answer(&db, &live, &session.user, id, None, None).await
}

async fn answer_occurrence(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, date)): Path<(EventId, Date)>,
    Json(GiveAnswer { answer }): Json<GiveAnswer>,
) -> Result<StatusCode, ApiError> {
    save_answer(&db, &live, &session.user, id, Some(date), Some(answer)).await
}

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
        inbox::record_answer(&mut tx, id, &date, user.id, answer).await?;
    }
    live.commit(tx, &[(project_id, Item::Event(id))]).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn date_key(date: Option<Date>) -> String {
    date.map_or_default(|date| date.to_string())
}

pub async fn is_for(
    db: &mut SqliteConnection,
    id: EventId,
    date: &str,
    user_id: UserId,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"WITH choice AS (
             SELECT for_everyone, date FROM event_exceptions
             WHERE event_id = ?1 AND date = ?2 AND for_everyone IS NOT NULL
             UNION ALL
             SELECT for_everyone, '' FROM events WHERE id = ?1
             LIMIT 1
           )
           SELECT for_everyone OR EXISTS(
             SELECT 1 FROM event_participants
             WHERE event_id = ?1 AND event_participants.date = choice.date AND user_id = ?3
           ) AS "is_for!: bool" FROM choice"#,
        id,
        date,
        user_id
    )
    .fetch_one(db)
    .await
}

pub async fn set_audience(
    db: &mut SqliteConnection,
    id: EventId,
    date: Option<Date>,
    project_id: ProjectId,
    invited_by: UserId,
    audience: Audience,
) -> Result<(), ApiError> {
    let for_everyone = matches!(audience, Audience::Everyone);
    let members = match audience {
        Audience::Everyone => BTreeSet::new(),
        Audience::Chosen { members } => members,
    };
    let key = date_key(date);
    match date {
        None => sqlx::query!(
            "UPDATE events SET for_everyone = ? WHERE id = ?",
            for_everyone,
            id
        ),
        Some(_) => sqlx::query!(
            "UPDATE event_exceptions SET for_everyone = ? WHERE event_id = ? AND date = ?",
            for_everyone,
            id,
            key
        ),
    }
    .execute(&mut *db)
    .await?;
    let earlier = sqlx::query_scalar!(
        r#"SELECT user_id AS "user_id: UserId" FROM event_participants
           WHERE event_id = ? AND date = ?"#,
        id,
        key
    )
    .fetch_all(&mut *db)
    .await?
    .into_iter()
    .collect();
    for user_id in members.difference(&earlier) {
        let added = sqlx::query!(
            "INSERT INTO event_participants (event_id, date, user_id, invited_by)
             SELECT ?, ?, user_id, ? FROM project_members WHERE project_id = ? AND user_id = ?",
            id,
            key,
            invited_by,
            project_id,
            user_id
        )
        .execute(&mut *db)
        .await?;
        if added.rows_affected() == 0 {
            return Err(ApiError::NotAMember);
        }
    }
    for user_id in earlier.difference(&members) {
        sqlx::query!(
            "DELETE FROM event_participants WHERE event_id = ? AND date = ? AND user_id = ?",
            id,
            key,
            user_id
        )
        .execute(&mut *db)
        .await?;
    }
    remove_unasked_answers(db, id).await?;
    Ok(())
}

async fn remove_unasked_answers(db: &mut SqliteConnection, id: EventId) -> sqlx::Result<()> {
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
        "INSERT INTO event_participants (event_id, date, user_id, invited_by)
         SELECT ?, date, user_id, invited_by FROM event_participants WHERE event_id = ? AND date = ''",
        new_id,
        id
    )
    .execute(&mut *db)
    .await?;
    sqlx::query!(
        "UPDATE event_participants SET event_id = ? WHERE event_id = ? AND date >= ?",
        new_id,
        id,
        date
    )
    .execute(&mut *db)
    .await?;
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
