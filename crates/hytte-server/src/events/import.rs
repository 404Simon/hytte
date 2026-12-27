use std::collections::{BTreeMap, HashMap, HashSet};

use hytte_core::Schedule;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, types};
use uuid::Uuid;

use super::answers::Answer;
use super::exceptions::{self, EventException};
use super::extras::Extras;
use super::text::{Description, Location, Title};
use super::{EventContent, EventId, insert, set_schedule};
use crate::calendars::CalendarId;
use crate::changes::Change;
use crate::projects::ProjectId;
use crate::users::UserId;

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportedEvent {
    pub source: String,
    pub title: Title,
    pub description: Description,
    pub location: Location,
    pub schedule: Schedule,
    pub exceptions: Vec<EventException>,
    pub answers: Option<BTreeMap<String, Answer>>,
    pub extras: Vec<Extras>,
    pub locked: bool,
}

struct Known {
    id: EventId,
    content: Option<String>,
    unsent: bool,
    trashed: bool,
}

pub async fn import(
    db: &mut SqliteConnection,
    project_id: ProjectId,
    calendar_id: CalendarId,
    owner: UserId,
    events: Vec<ImportedEvent>,
) -> anyhow::Result<Vec<Change>> {
    let mut known: HashMap<_, _> = sqlx::query!(
        r#"SELECT event_id AS "id: EventId", source, content, unsent > 0 AS "unsent!: bool",
                  deleted_at IS NOT NULL AS "trashed!: bool"
           FROM imported_events JOIN events ON id = event_id WHERE calendar_id = ?"#,
        calendar_id
    )
    .fetch_all(&mut *db)
    .await?
    .into_iter()
    .map(|event| {
        let known = Known {
            id: event.id,
            content: event.content,
            unsent: event.unsent,
            trashed: event.trashed,
        };
        (event.source, known)
    })
    .collect();
    let leaving: HashSet<_> = sqlx::query_scalar!(
        r#"SELECT source AS "source!: String" FROM (
             SELECT source, subscription_id FROM unsent_removals
             UNION ALL
             SELECT source, moved_from FROM imported_events
           ) JOIN calendars USING (subscription_id)
           WHERE calendars.id = ?"#,
        calendar_id
    )
    .fetch_all(&mut *db)
    .await?
    .into_iter()
    .collect();
    let mut changes = Vec::new();
    for event in events {
        let content = serde_json::to_string(&event)?;
        let id = match known.remove(&event.source) {
            Some(known) if known.unsent || known.content.as_ref() == Some(&content) => continue,
            Some(known) => {
                update(db, known.id, &event).await?;
                known.id
            }
            None if leaving.contains(&event.source) => continue,
            None => create(db, calendar_id, &event).await?,
        };
        let extras = types::Json(event.extras);
        sqlx::query!(
            "INSERT OR REPLACE INTO imported_events (event_id, source, content, extras, locked)
             VALUES (?, ?, ?, ?, ?)",
            id,
            event.source,
            content,
            extras,
            event.locked
        )
        .execute(&mut *db)
        .await?;
        for EventException {
            date,
            cancelled,
            changes,
        } in event.exceptions
        {
            exceptions::save(db, id, date, cancelled, changes).await?;
        }
        if let Some(answers) = event.answers {
            invite(db, id, owner, answers).await?;
        }
        changes.push(Change::updated(project_id, id));
    }
    for known in known.into_values() {
        if !known.unsent && !known.trashed {
            sqlx::query!("DELETE FROM events WHERE id = ?", known.id)
                .execute(&mut *db)
                .await?;
            changes.push(Change::removed(project_id, known.id));
        }
    }
    Ok(changes)
}

async fn create(
    db: &mut SqliteConnection,
    calendar_id: CalendarId,
    event: &ImportedEvent,
) -> sqlx::Result<EventId> {
    let id = EventId(Uuid::now_v7());
    let content = EventContent {
        title: &event.title,
        description: &event.description,
        location: &event.location,
        schedule: event.schedule.clone(),
    };
    insert(db, id, calendar_id, content, None).await?;
    Ok(id)
}

async fn update(
    db: &mut SqliteConnection,
    id: EventId,
    event: &ImportedEvent,
) -> anyhow::Result<()> {
    sqlx::query!(
        "UPDATE events SET title = ?, description = ?, location = ?, deleted_at = NULL
         WHERE id = ?",
        event.title,
        event.description,
        event.location,
        id
    )
    .execute(&mut *db)
    .await?;
    exceptions::prune(db, id, &event.schedule).await?;
    set_schedule(db, id, event.schedule.clone()).await?;
    sqlx::query!(
        "UPDATE event_exceptions SET cancelled_at = NULL, changes = '{}' WHERE event_id = ?",
        id
    )
    .execute(&mut *db)
    .await?;
    sqlx::query!(
        "DELETE FROM event_exceptions WHERE event_id = ? AND for_everyone IS NULL",
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

async fn invite(
    db: &mut SqliteConnection,
    id: EventId,
    user_id: UserId,
    answers: BTreeMap<String, Answer>,
) -> sqlx::Result<()> {
    sqlx::query!("UPDATE events SET for_everyone = 0 WHERE id = ?", id)
        .execute(&mut *db)
        .await?;
    sqlx::query!(
        "INSERT OR IGNORE INTO event_participants (event_id, date, user_id) VALUES (?, '', ?)",
        id,
        user_id
    )
    .execute(&mut *db)
    .await?;
    sqlx::query!(
        "DELETE FROM event_answers WHERE event_id = ? AND user_id = ?",
        id,
        user_id
    )
    .execute(&mut *db)
    .await?;
    for (date, answer) in answers {
        sqlx::query!(
            "INSERT INTO event_answers (event_id, user_id, date, answer) VALUES (?, ?, ?, ?)",
            id,
            user_id,
            date,
            answer
        )
        .execute(&mut *db)
        .await?;
    }
    Ok(())
}
