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
use crate::error::ApiError;
use crate::projects::ProjectId;
use crate::users::UserId;

pub struct Unsent {
    pub id: EventId,
    pub source: String,
    pub before: Option<ImportedEvent>,
    pub after: Option<ImportedEvent>,
    pub moved_from: Option<SubscriptionId>,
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
) -> Result<(), ApiError> {
    let Some(left) = sqlx::query!(
        r#"SELECT old.subscription_id AS "subscription_id!: SubscriptionId",
                  extras AS "extras: types::Json<Vec<Extras>>",
                  new.subscription_id IS old.subscription_id AS "same_source!: bool",
                  EXISTS(
                    SELECT 1 FROM google_calendars AS here
                    JOIN google_calendars AS there USING (account_id)
                    WHERE here.subscription_id = old.subscription_id
                      AND there.subscription_id = new.subscription_id
                  ) AS "same_account!: bool"
           FROM imported_events
           JOIN events ON events.id = event_id
           JOIN calendars AS old ON old.id = calendar_id
           JOIN calendars AS new ON new.id = ?
           WHERE event_id = ? AND new.id <> old.id"#,
        next,
        id
    )
    .fetch_optional(&mut *db)
    .await?
    else {
        return Ok(());
    };
    if left.same_source {
        return Err(ApiError::Conflict);
    }
    if left.same_account {
        sqlx::query!(
            "UPDATE imported_events SET moved_from = nullif(
               coalesce(moved_from, ?), (SELECT subscription_id FROM calendars WHERE id = ?)
             ) WHERE event_id = ?",
            left.subscription_id,
            next,
            id
        )
        .execute(db)
        .await?;
        return Ok(());
    }
    if Extras::of_series(&left.extras).needs_its_calendar() {
        return Err(ApiError::Conflict);
    }
    sqlx::query!(
        "INSERT OR IGNORE INTO unsent_removals (subscription_id, source)
         SELECT coalesce(moved_from, ?), source FROM imported_events WHERE event_id = ?",
        left.subscription_id,
        id
    )
    .execute(&mut *db)
    .await?;
    sqlx::query!("DELETE FROM imported_events WHERE event_id = ?", id)
        .execute(db)
        .await?;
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
                  extras AS "extras: types::Json<Vec<Extras>>",
                  moved_from AS "moved_from: SubscriptionId",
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
            Some(load(&mut *db, row.id, row.source.clone(), owner, row.extras.0).await?)
        };
        events.push(Unsent {
            id: row.id,
            source: row.source,
            before,
            after,
            moved_from: row.moved_from,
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

pub async fn arrived(
    db: &mut SqliteConnection,
    id: EventId,
    subscription_id: SubscriptionId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE imported_events SET moved_from = (
           SELECT nullif(?, subscription_id)
           FROM events JOIN calendars ON calendars.id = calendar_id WHERE events.id = event_id
         ) WHERE event_id = ?",
        subscription_id,
        id
    )
    .execute(db)
    .await?;
    Ok(())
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
    if event.before.is_none() || event.moved_from.is_some() {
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
