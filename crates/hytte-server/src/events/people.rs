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

#[derive(Default, Serialize, Deserialize)]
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
enum Answer {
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
    if !is_for(&mut tx, id, user.id).await? {
        return Err(ApiError::Forbidden);
    }
    if let Some(date) = date {
        exceptions::load_changes(&mut tx, id, date).await?;
    }
    let date = date.map_or_default(|date| date.to_string());
    match answer {
        Some(answer) => {
            sqlx::query!(
                "INSERT OR REPLACE INTO event_answers (event_id, user_id, date, answer)
                 VALUES (?, ?, ?, ?)",
                id,
                user.id,
                date,
                answer
            )
            .execute(&mut *tx)
            .await?;
        }
        None => {
            sqlx::query!(
                "DELETE FROM event_answers WHERE event_id = ? AND user_id = ? AND date = ?",
                id,
                user.id,
                date
            )
            .execute(&mut *tx)
            .await?;
        }
    }
    live.commit(tx, &[(project_id, Item::Event(id))]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn is_for(db: &mut SqliteConnection, id: EventId, user_id: UserId) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT for_everyone OR EXISTS(
             SELECT 1 FROM event_participants WHERE event_id = id AND user_id = ?
           ) AS "is_for!: bool" FROM events WHERE id = ?"#,
        user_id,
        id
    )
    .fetch_one(db)
    .await
}

pub async fn set_audience(
    db: &mut SqliteConnection,
    id: EventId,
    project_id: ProjectId,
    audience: Audience,
) -> Result<(), ApiError> {
    sqlx::query!("DELETE FROM event_participants WHERE event_id = ?", id)
        .execute(&mut *db)
        .await?;
    let for_everyone = matches!(audience, Audience::Everyone);
    sqlx::query!(
        "UPDATE events SET for_everyone = ? WHERE id = ?",
        for_everyone,
        id
    )
    .execute(&mut *db)
    .await?;
    let Audience::Chosen { members } = audience else {
        return Ok(());
    };
    for user_id in members {
        let added = sqlx::query!(
            "INSERT INTO event_participants (event_id, user_id)
             SELECT ?, user_id FROM project_members WHERE project_id = ? AND user_id = ?",
            id,
            project_id,
            user_id
        )
        .execute(&mut *db)
        .await?;
        if added.rows_affected() == 0 {
            return Err(ApiError::NotAMember);
        }
    }
    sqlx::query!(
        "DELETE FROM event_answers WHERE event_id = ?1
         AND user_id NOT IN (SELECT user_id FROM event_participants WHERE event_id = ?1)",
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn copy(
    db: &mut SqliteConnection,
    id: EventId,
    date: Date,
    new_id: EventId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO event_participants (event_id, user_id)
         SELECT ?, user_id FROM event_participants WHERE event_id = ?",
        new_id,
        id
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
    let date = date.to_string();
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
