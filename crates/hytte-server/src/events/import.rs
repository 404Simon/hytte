use std::collections::HashMap;

use hytte_core::Schedule;
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::SqliteConnection;
use uuid::Uuid;

use super::exceptions::{self, EventException};
use super::text::{Description, Location, Title};
use super::{EventContent, EventId, insert, set_schedule};
use crate::calendars::CalendarId;
use crate::changes::Change;
use crate::projects::ProjectId;

#[derive(Serialize)]
pub struct ImportedEvent {
    pub source: String,
    pub title: Title,
    pub description: Description,
    pub location: Location,
    pub schedule: Schedule,
    pub exceptions: Vec<EventException>,
}

pub async fn import(
    db: &mut SqliteConnection,
    project_id: ProjectId,
    calendar_id: CalendarId,
    events: Vec<ImportedEvent>,
) -> anyhow::Result<Vec<Change>> {
    let mut known: HashMap<_, _> = sqlx::query!(
        r#"SELECT event_id AS "id: EventId", source, digest
           FROM imported_events JOIN events ON id = event_id WHERE calendar_id = ?"#,
        calendar_id
    )
    .fetch_all(&mut *db)
    .await?
    .into_iter()
    .map(|event| (event.source, (event.id, event.digest)))
    .collect();
    let mut changes = Vec::new();
    for event in events {
        let digest = Sha256::digest(serde_json::to_vec(&event)?).to_vec();
        let id = match known.remove(&event.source) {
            Some((_, earlier)) if earlier == digest => continue,
            Some((id, _)) => {
                update(db, id, &event).await?;
                id
            }
            None => create(db, calendar_id, &event).await?,
        };
        sqlx::query!(
            "INSERT OR REPLACE INTO imported_events (event_id, source, digest) VALUES (?, ?, ?)",
            id,
            event.source,
            digest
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
        changes.push(Change::updated(project_id, id));
    }
    for (id, _) in known.into_values() {
        sqlx::query!("DELETE FROM events WHERE id = ?", id)
            .execute(&mut *db)
            .await?;
        changes.push(Change::removed(project_id, id));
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
        "UPDATE events SET title = ?, description = ?, location = ? WHERE id = ?",
        event.title,
        event.description,
        event.location,
        id
    )
    .execute(&mut *db)
    .await?;
    exceptions::prune(db, id, &event.schedule).await?;
    set_schedule(db, id, event.schedule.clone()).await?;
    sqlx::query!("DELETE FROM event_exceptions WHERE event_id = ?", id)
        .execute(db)
        .await?;
    Ok(())
}
