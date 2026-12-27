use std::collections::BTreeSet;

use hytte_core::Date;
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;

use super::{EventId, answers};
use utoipa::ToSchema;

use crate::error::ApiError;
use crate::projects::ProjectId;
use crate::users::UserId;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Audience {
    #[default]
    Everyone,
    Chosen {
        members: BTreeSet<UserId>,
    },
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
    answers::remove_unasked(db, id).await?;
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
    .execute(db)
    .await?;
    Ok(())
}
