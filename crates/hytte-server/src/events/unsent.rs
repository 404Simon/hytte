use sqlx::{SqliteConnection, types};
use uuid::Uuid;

use super::EventId;
use super::answers::Answer;
use super::exceptions::{Changes, EventException};
use super::extras::Extras;
use super::import::ImportedEvent;
use super::text::{Description, Location, Title};
use crate::calendars::{CalendarId, SubscriptionId};
use crate::changes::Change;
use crate::projects::ProjectId;
use crate::users::UserId;

pub struct Unsent {
    pub id: EventId,
    pub source: String,
    pub before: Option<ImportedEvent>,
    pub after: Option<ImportedEvent>,
    version: i64,
}

pub async fn mark(db: &mut SqliteConnection, id: impl Into<Uuid>) -> sqlx::Result<()> {
    let id = id.into();
    sqlx::query!(
        "INSERT INTO imported_events (event_id, source, unsent)
         SELECT events.id, lower(hex(events.id)), 1
         FROM events JOIN calendars ON calendars.id = calendar_id
         WHERE events.id = ? AND access = 'edit'
         ON CONFLICT (event_id) DO UPDATE SET unsent = unsent + 1",
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn mark_answer(db: &mut SqliteConnection, id: EventId) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE imported_events SET unsent = unsent + 1
         WHERE event_id = ? AND content ->> '$.answers' IS NOT NULL",
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn leave_calendar(
    db: &mut SqliteConnection,
    id: EventId,
    next: CalendarId,
) -> sqlx::Result<()> {
    let left = sqlx::query!(
        r#"SELECT subscription_id AS "subscription_id!: SubscriptionId", source
           FROM imported_events
           JOIN events ON events.id = event_id JOIN calendars ON calendars.id = calendar_id
           WHERE event_id = ? AND calendar_id <> ?"#,
        id,
        next
    )
    .fetch_optional(&mut *db)
    .await?;
    if let Some(left) = left {
        sqlx::query!(
            "INSERT OR IGNORE INTO unsent_removals (subscription_id, source) VALUES (?, ?)",
            left.subscription_id,
            left.source
        )
        .execute(&mut *db)
        .await?;
        sqlx::query!("DELETE FROM imported_events WHERE event_id = ?", id)
            .execute(db)
            .await?;
    }
    Ok(())
}

pub async fn unsent_events(
    db: &mut SqliteConnection,
    subscription_id: SubscriptionId,
    owner: UserId,
) -> anyhow::Result<Vec<Unsent>> {
    let rows = sqlx::query!(
        r#"SELECT event_id AS "id: EventId", source,
                  content AS "before: types::Json<ImportedEvent>", unsent,
                  events.deleted_at IS NOT NULL AS "deleted!: bool"
           FROM imported_events
           JOIN events ON events.id = event_id JOIN calendars ON calendars.id = calendar_id
           WHERE unsent > 0 AND subscription_id = ?"#,
        subscription_id
    )
    .fetch_all(&mut *db)
    .await?;
    let mut events = Vec::new();
    for row in rows {
        let before = row.before.map(|types::Json(event)| event);
        let after = if row.deleted {
            None
        } else {
            let answered = before.as_ref().is_some_and(|event| event.answers.is_some());
            let owner = answered.then_some(owner);
            let extras = before.as_ref().map(|event| event.extras.clone());
            let extras = extras.unwrap_or_default();
            Some(load(&mut *db, row.id, row.source.clone(), owner, extras).await?)
        };
        events.push(Unsent {
            id: row.id,
            source: row.source,
            before,
            after,
            version: row.unsent,
        });
    }
    Ok(events)
}

async fn load(
    db: &mut SqliteConnection,
    id: EventId,
    source: String,
    invited: Option<UserId>,
    extras: Vec<Extras>,
) -> anyhow::Result<ImportedEvent> {
    let event = sqlx::query!(
        r#"SELECT title AS "title: Title", description AS "description: Description",
                  location AS "location: Location",
                  schedule AS "schedule: types::Json<hytte_core::Schedule>"
           FROM events WHERE id = ?"#,
        id
    )
    .fetch_one(&mut *db)
    .await?;
    let mut exceptions = Vec::new();
    for exception in sqlx::query!(
        r#"SELECT date, cancelled_at IS NOT NULL AS "cancelled!: bool",
                  changes AS "changes: types::Json<Changes>"
           FROM event_exceptions WHERE event_id = ? ORDER BY date"#,
        id
    )
    .fetch_all(&mut *db)
    .await?
    {
        exceptions.push(EventException {
            date: exception.date.parse()?,
            cancelled: exception.cancelled,
            changes: exception.changes.0,
        });
    }
    let answers = match invited {
        None => None,
        Some(user_id) => Some(
            sqlx::query!(
                r#"SELECT date, answer AS "answer: Answer" FROM event_answers
                   WHERE event_id = ? AND user_id = ?"#,
                id,
                user_id
            )
            .fetch_all(db)
            .await?
            .into_iter()
            .map(|given| (given.date, given.answer))
            .collect(),
        ),
    };
    Ok(ImportedEvent {
        source,
        title: event.title,
        description: event.description,
        location: event.location,
        schedule: event.schedule.0,
        exceptions,
        answers,
        extras,
        locked: false,
    })
}

pub async fn sent(db: &mut SqliteConnection, event: Unsent) -> sqlx::Result<()> {
    let content = event.after.map(types::Json);
    sqlx::query!(
        "UPDATE imported_events SET content = ?, unsent = iif(unsent = ?, 0, unsent)
         WHERE event_id = ?",
        content,
        event.version,
        event.id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn reject(
    db: &mut SqliteConnection,
    project_id: ProjectId,
    event: &Unsent,
) -> sqlx::Result<Option<Change>> {
    if event.before.is_none() {
        sqlx::query!("DELETE FROM events WHERE id = ?", event.id)
            .execute(db)
            .await?;
        return Ok(Some(Change::removed(project_id, event.id)));
    }
    sqlx::query!(
        "UPDATE imported_events SET content = NULL, unsent = 0 WHERE event_id = ?",
        event.id
    )
    .execute(db)
    .await?;
    Ok(None)
}
