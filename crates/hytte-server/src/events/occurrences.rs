use axum::Json;
use axum::extract::{Query, State};
use hytte_core::{Date, Exception, Range, Schedule, Span, Zone};
use serde::Serialize;
use sqlx::{SqlitePool, types};
use tokio::task::spawn_blocking;

use super::EventId;
use super::exceptions::{Changes, EventException};
use super::text::{Description, Location, Title};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::CalendarId;
use crate::error::ApiError;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(list))
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EventOccurrence {
    pub event_id: EventId,
    pub calendar_id: CalendarId,
    pub date: Option<Date>,
    pub title: Title,
    pub description: Description,
    pub location: Location,
    pub span: Span,
}

pub struct Event {
    pub id: EventId,
    pub calendar_id: CalendarId,
    pub title: Title,
    pub description: Description,
    pub location: Location,
    pub schedule: types::Json<Schedule>,
    pub exceptions: types::Json<Vec<EventException>>,
}

#[utoipa::path(get, path = "/occurrences", params(("from" = Date, Query), ("to" = Date, Query), ("zone" = Zone, Query)), responses((status = 200, body = Vec<EventOccurrence>)))]
async fn list(
    session: Session,
    State(db): State<SqlitePool>,
    Query(range): Query<Range>,
) -> Result<Json<Vec<EventOccurrence>>, ApiError> {
    let [from, to] = [range.from().to_string(), range.to().to_string()];
    let events = sqlx::query_as!(
        Event,
        r#"SELECT id AS "id: EventId", calendar_id AS "calendar_id: CalendarId",
                  title AS "title: Title", description AS "description: Description",
                  location AS "location: Location", schedule AS "schedule: types::Json<Schedule>",
                  exceptions AS "exceptions!: types::Json<Vec<EventException>>"
           FROM live_events
           JOIN project_members USING (project_id)
           JOIN exceptions_by_event ON event_id = id
           WHERE user_id = ?
             AND (last_day IS NULL
                  OR (first_day <= date(?, '+2 days') AND last_day >= date(?, '-2 days')))
           ORDER BY first_day, id"#,
        session.user.id,
        to,
        from
    )
    .fetch_all(&db)
    .await?;
    let occurrences = spawn_blocking(move || {
        events
            .into_iter()
            .flat_map(|event| event.occurrences(&range))
            .collect()
    });
    Ok(Json(occurrences.await.map_err(anyhow::Error::from)?))
}

impl Event {
    pub fn occurrences(self, range: &Range) -> Vec<EventOccurrence> {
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
