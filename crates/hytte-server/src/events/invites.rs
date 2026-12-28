use hytte_core::{Date, Schedule};
use serde::Serialize;
use sqlx::{SqliteConnection, types};

use super::exceptions::Changes;
use super::text::Title;
use super::{EventId, yesterday};
use utoipa::ToSchema;

use crate::projects::ProjectId;
use crate::users::{Name, UserId};

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EventInvite {
    event_id: EventId,
    project_id: ProjectId,
    date: Option<Date>,
    title: Title,
    schedule: Schedule,
    invited_by: Option<Name>,
}

pub async fn unanswered_invites(
    db: &mut SqliteConnection,
    user_id: UserId,
) -> anyhow::Result<Vec<EventInvite>> {
    let yesterday = yesterday(&mut *db).await?;
    let invites = sqlx::query!(
        r#"SELECT invite.event_id AS "event_id: EventId", event.project_id AS "project_id: ProjectId",
                  invite.date, title AS "title: Title",
                  schedule AS "schedule: types::Json<Schedule>",
                  changes AS "changes?: types::Json<Changes>", inviter.name AS "invited_by?: Name"
           FROM event_participants AS invite
           JOIN live_events AS event ON event.id = invite.event_id
           JOIN project_members USING (project_id, user_id)
           LEFT JOIN event_exceptions AS exception USING (event_id, date)
           LEFT JOIN users AS inviter ON inviter.id = invited_by
           WHERE user_id = ?1 AND invited_by IS NOT ?1 AND cancelled_at IS NULL
             AND NOT EXISTS(
               SELECT 1 FROM event_answers AS given
               WHERE given.event_id = invite.event_id AND given.user_id = ?1
                 AND given.date = invite.date
             )
             AND NOT EXISTS(
               SELECT 1 FROM imported_events AS imported
               JOIN calendars ON calendars.id = event.calendar_id
               JOIN imported_events AS earlier USING (source)
               JOIN live_events AS copy ON copy.id = earlier.event_id
               JOIN calendars AS linked ON linked.id = copy.calendar_id
               JOIN event_participants AS shown ON shown.event_id = copy.id
               WHERE imported.event_id = event.id AND copy.id < event.id
                 AND linked.subscription_id = calendars.subscription_id
                 AND shown.user_id = ?1 AND shown.date = invite.date AND shown.invited_by IS NULL
             )
             AND (invite.date = '' OR NOT (event.for_everyone OR EXISTS(
               SELECT 1 FROM event_participants AS series
               WHERE series.event_id = invite.event_id AND series.user_id = ?1 AND series.date = ''
             )))
           ORDER BY invite.event_id, invite.date"#,
        user_id
    )
    .fetch_all(db)
    .await?;
    let mut unanswered = Vec::new();
    for invite in invites {
        let date: Option<Date> = match invite.date.as_str() {
            "" => None,
            date => Some(date.parse()?),
        };
        let types::Json(changes) = invite.changes.unwrap_or_default();
        let schedule = match date {
            None => invite.schedule.0,
            Some(date) => changes
                .span
                .unwrap_or_else(|| invite.schedule.span().starting_on(date))
                .into(),
        };
        if !schedule.is_over(yesterday) {
            unanswered.push(EventInvite {
                event_id: invite.event_id,
                project_id: invite.project_id,
                date,
                title: changes.title.unwrap_or(invite.title),
                schedule,
                invited_by: invite.invited_by,
            });
        }
    }
    Ok(unanswered)
}
