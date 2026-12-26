use hytte_core::Schedule;
use serde::Serialize;
use sqlx::{SqliteConnection, SqliteExecutor, types};

use super::EventId;
use super::exceptions::EventException;
use super::people::{Audience, GivenAnswer};
use super::text::{Description, Location, Title};
use crate::calendars::CalendarId;
use crate::projects::ProjectId;
use crate::reminders::Reminders;
use crate::users::UserId;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncedEvent {
    id: EventId,
    calendar_id: CalendarId,
    title: Title,
    description: Description,
    location: Location,
    schedule: types::Json<Schedule>,
    exceptions: types::Json<Vec<EventException>>,
    audience: types::Json<Audience>,
    answers: types::Json<Vec<GivenAnswer>>,
    reminders: Option<types::Json<Reminders>>,
}

pub async fn changed_since(
    db: impl SqliteExecutor<'_>,
    project_id: ProjectId,
    revision: i64,
    user_id: UserId,
) -> sqlx::Result<Vec<SyncedEvent>> {
    sqlx::query_as!(
        SyncedEvent,
        r#"SELECT id AS "id: EventId", calendar_id AS "calendar_id: CalendarId",
                  title AS "title: Title", description AS "description: Description",
                  location AS "location: Location", schedule AS "schedule: types::Json<Schedule>",
                  exceptions AS "exceptions!: types::Json<Vec<EventException>>",
                  iif(for_everyone, json_object('kind', 'everyone'), json_object(
                    'kind', 'chosen',
                    'members', json((
                      SELECT json_group_array(lower(hex(user_id)))
                      FROM event_participants JOIN project_members USING (user_id)
                      WHERE event_id = live_events.id AND project_id = live_events.project_id
                    ))
                  )) AS "audience!: types::Json<Audience>",
                  (
                    SELECT json_group_array(json_object(
                      'user_id', lower(hex(user_id)), 'date', nullif(date, ''), 'answer', answer
                    ))
                    FROM event_answers JOIN project_members USING (user_id)
                    WHERE event_id = live_events.id AND project_id = live_events.project_id
                  ) AS "answers!: types::Json<Vec<GivenAnswer>>",
                  (
                    SELECT reminders FROM event_reminders
                    WHERE event_id = live_events.id AND user_id = ?
                  ) AS "reminders: types::Json<Reminders>"
           FROM live_events JOIN exceptions_by_event ON event_id = id
           WHERE project_id = ? AND revision > ? ORDER BY revision"#,
        user_id,
        project_id,
        revision
    )
    .fetch_all(db)
    .await
}

pub async fn set_revision(
    db: &mut SqliteConnection,
    id: EventId,
    revision: i64,
) -> sqlx::Result<()> {
    sqlx::query!("UPDATE events SET revision = ? WHERE id = ?", revision, id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn set_revision_in(
    db: &mut SqliteConnection,
    calendar_id: CalendarId,
    revision: i64,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE events SET revision = ? WHERE calendar_id = ?",
        revision,
        calendar_id
    )
    .execute(db)
    .await?;
    Ok(())
}
