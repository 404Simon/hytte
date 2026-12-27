use hytte_core::Schedule;
use serde::Serialize;
use sqlx::{SqliteExecutor, types};

use super::EventId;
use super::answers::GivenAnswer;
use super::audience::Audience;
use super::exceptions::EventException;
use super::extras::Extras;
use super::text::{Description, Location, Title};
use utoipa::ToSchema;

use crate::calendars::CalendarId;
use crate::projects::ProjectId;
use crate::reminders::Reminders;
use crate::users::UserId;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SyncedEvent {
    id: EventId,
    calendar_id: CalendarId,
    title: Title,
    description: Description,
    location: Location,
    #[schema(value_type = Schedule)]
    schedule: types::Json<Schedule>,
    #[schema(value_type = Vec<EventException>)]
    exceptions: types::Json<Vec<EventException>>,
    #[schema(value_type = Audience)]
    audience: types::Json<Audience>,
    #[schema(value_type = Vec<GivenAnswer>)]
    answers: types::Json<Vec<GivenAnswer>>,
    #[schema(value_type = Vec<Extras>)]
    extras: types::Json<Vec<Extras>>,
    #[schema(value_type = Option<Reminders>)]
    reminders: Option<types::Json<Reminders>>,
    locked: bool,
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
                  (
                    SELECT audience FROM audiences WHERE event_id = live_events.id AND date = ''
                  ) AS "audience!: types::Json<Audience>",
                  (
                    SELECT json_group_array(json_object(
                      'user_id', lower(hex(user_id)), 'date', nullif(date, ''), 'answer', answer
                    ))
                    FROM event_answers JOIN project_members USING (user_id)
                    WHERE event_id = live_events.id AND project_id = live_events.project_id
                  ) AS "answers!: types::Json<Vec<GivenAnswer>>",
                  coalesce((
                    SELECT extras FROM imported_events
                    JOIN projects ON projects.id = live_events.project_id AND personal_of IS NOT NULL
                    WHERE event_id = live_events.id
                  ), '[]') AS "extras!: types::Json<Vec<Extras>>",
                  (
                    SELECT reminders FROM event_reminders
                    WHERE event_id = live_events.id AND user_id = ?
                  ) AS "reminders: types::Json<Reminders>",
                  locked AS "locked!: bool"
           FROM live_events
           JOIN item_revisions ON item_id = id AND item_revisions.project_id = live_events.project_id
           JOIN exceptions_by_event ON event_id = id
           WHERE live_events.project_id = ? AND revision > ? ORDER BY revision"#,
        user_id,
        project_id,
        revision
    )
    .fetch_all(db)
    .await
}
