use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use hytte_core::{Date, Exception, Range, Schedule, Span};
use serde::Serialize;
use sqlx::{SqlitePool, types};

use super::EventId;
use super::exceptions::{Changes, EventException};
use super::text::{Description, Location, Title};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::CalendarId;
use crate::error::ApiError;

pub fn router() -> Router<AppState> {
    Router::new().route("/occurrences", get(list))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EventOccurrence {
    event_id: EventId,
    calendar_id: CalendarId,
    date: Option<Date>,
    title: Title,
    description: Description,
    location: Location,
    span: Span,
}

struct Event {
    id: EventId,
    calendar_id: CalendarId,
    title: Title,
    description: Description,
    location: Location,
    schedule: types::Json<Schedule>,
    exceptions: types::Json<Vec<EventException>>,
}

async fn list(
    session: Session,
    State(db): State<SqlitePool>,
    Query(range): Query<Range>,
) -> Result<Json<Vec<EventOccurrence>>, ApiError> {
    let [from, to] = [range.from().to_string(), range.to().to_string()];
    let events = sqlx::query_as!(
        Event,
        r#"SELECT events.id AS "id: EventId", calendar_id AS "calendar_id: CalendarId",
                  title AS "title: Title", description AS "description: Description",
                  location AS "location: Location", schedule AS "schedule: types::Json<Schedule>",
                  (SELECT json_group_array(json_object(
                     'date', date,
                     'cancelled', json(iif(cancelled, 'true', 'false')),
                     'changes', json(changes)
                   )) FROM event_exceptions WHERE event_id = events.id
                  ) AS "exceptions!: types::Json<Vec<EventException>>"
           FROM events
           JOIN calendars ON calendars.id = calendar_id
           JOIN project_members ON project_members.project_id = calendars.project_id
           WHERE user_id = ?
             AND (last_day IS NULL
                  OR (first_day <= date(?, '+2 days') AND last_day >= date(?, '-2 days')))
           ORDER BY first_day, events.id"#,
        session.user.id,
        to,
        from
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(
        events
            .into_iter()
            .flat_map(|event| event.occurrences(&range))
            .collect(),
    ))
}

impl Event {
    fn occurrences(self, range: &Range) -> Vec<EventOccurrence> {
        let exceptions = self
            .exceptions
            .iter()
            .filter_map(
                |EventException {
                     date,
                     cancelled,
                     changes,
                 }| {
                    let exception = if *cancelled {
                        Exception::Cancelled
                    } else {
                        Exception::Moved(changes.span.clone()?)
                    };
                    Some((*date, exception))
                },
            )
            .collect();
        self.schedule
            .occurrences(range, &exceptions)
            .into_iter()
            .map(|occurrence| {
                let changes = self
                    .exceptions
                    .iter()
                    .find(|exception| exception.date == occurrence.date)
                    .map(|exception| &exception.changes);
                let Changes {
                    title,
                    description,
                    location,
                    ..
                } = changes.cloned().unwrap_or_default();
                EventOccurrence {
                    event_id: self.id,
                    calendar_id: self.calendar_id,
                    date: self.schedule.repeats().then_some(occurrence.date),
                    title: title.unwrap_or_else(|| self.title.clone()),
                    description: description.unwrap_or_else(|| self.description.clone()),
                    location: location.unwrap_or_else(|| self.location.clone()),
                    span: occurrence.span,
                }
            })
            .collect()
    }
}
