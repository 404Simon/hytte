use hytte_core::{Date, Exception, Range, Schedule, Span, Zone};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use sqlx::{SqlitePool, types};
use tokio::task::spawn_blocking;

use super::EventId;
use super::answers::has_declined;
use super::audience::{date_key, is_for};
use super::exceptions::EventException;
use super::text::{Location, Text, Title};
use crate::reminders::Reminders;
use crate::users::UserId;

type Short = Text<200>;

pub struct DueReminder {
    pub event_id: EventId,
    pub date: Date,
    pub title: Short,
    pub location: Short,
    pub span: Span,
    pub start: Timestamp,
    pub locked: bool,
}

pub async fn due_reminders(
    db: &SqlitePool,
    user_id: UserId,
    zone: &Zone,
    after: Timestamp,
    until: Timestamp,
) -> anyhow::Result<Vec<DueReminder>> {
    let [first, last] = [after, until].map(|time| TimeZone::UTC.to_datetime(time).date());
    let range = Range::new(
        first - 2.days(),
        last + (Reminders::DAYS_BEFORE + 2).days(),
        zone.clone(),
    )?;
    let [from, to] = [range.from().to_string(), range.to().to_string()];
    let events = sqlx::query!(
        r#"SELECT id AS "id: EventId", title AS "title: Title",
                  location AS "location: Location",
                  schedule AS "schedule: types::Json<Schedule>",
                  exceptions AS "exceptions!: types::Json<Vec<EventException>>",
                  reminders AS "reminders!: types::Json<Reminders>",
                  is_chosen AS "is_chosen!: bool", locked AS "locked!: bool"
           FROM (
             SELECT live_events.*, chosen.reminders IS NOT NULL AS is_chosen,
                    coalesce(chosen.reminders, iif(
                      schedule ->> '$.span.kind' = 'allDay',
                      preferences -> '$.reminders.allDay', preferences -> '$.reminders.timed'
                    )) AS reminders
             FROM live_events
             JOIN project_members AS member USING (project_id)
             LEFT JOIN event_reminders AS chosen
               ON chosen.event_id = id AND chosen.user_id = member.user_id
             LEFT JOIN calendar_preferences AS preference
               ON preference.calendar_id = live_events.calendar_id
                 AND preference.user_id = member.user_id
             WHERE member.user_id = ? AND first_day <= ? AND (last_day IS NULL OR last_day >= ?)
           )
           JOIN exceptions_by_event ON event_id = id
           WHERE reminders <> '[]'"#,
        user_id,
        to,
        from
    )
    .fetch_all(db)
    .await?;
    let zone = zone.clone();
    let candidates = spawn_blocking(move || {
        let mut candidates = Vec::new();
        for row in events {
            let exceptions = row
                .exceptions
                .iter()
                .filter_map(|exception| Some((exception.date, kind_of(exception)?)))
                .collect();
            for occurrence in row.schedule.occurrences(&range, &exceptions) {
                let start = occurrence.span.starts_at(&zone);
                if !row.reminders.fall_between(start, after, until) {
                    continue;
                }
                let date = occurrence.date;
                let mut exceptions = row.exceptions.iter();
                let changes = exceptions
                    .find(|exception| exception.date == date)
                    .map(|exception| &exception.changes);
                let title = changes.and_then(|changes| changes.title.as_ref());
                let location = changes.and_then(|changes| changes.location.as_ref());
                let reminder = DueReminder {
                    event_id: row.id,
                    date,
                    title: Text::shortened(title.unwrap_or(&row.title).as_str()),
                    location: Text::shortened(location.unwrap_or(&row.location).as_str()),
                    span: occurrence.span,
                    start,
                    locked: row.locked,
                };
                let key = date_key(row.schedule.repeats().then_some(date));
                candidates.push((reminder, key, row.is_chosen));
            }
        }
        candidates
    });
    let mut due = Vec::new();
    let mut db = db.acquire().await?;
    for (reminder, date, is_chosen) in candidates.await? {
        let id = reminder.event_id;
        let wanted = is_chosen || is_for(&mut db, id, &date, user_id).await?;
        if wanted && !has_declined(&mut db, id, &date, user_id).await? {
            due.push(reminder);
        }
    }
    Ok(due)
}

fn kind_of(exception: &EventException) -> Option<Exception> {
    if exception.cancelled {
        Some(Exception::Cancelled)
    } else {
        exception.changes.span.clone().map(Exception::Moved)
    }
}
