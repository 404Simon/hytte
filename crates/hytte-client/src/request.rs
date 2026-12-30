use hytte_core::{Moment, Schedule, Shape, Span, Zone};
use hytte_ics::{Details, Import, ImportedEvent, read_recurrence};
use jiff::civil::{Date, DateTime, Time};
use jiff::{Timestamp, ToSpan};

use crate::draft::next_hour;

#[derive(Clone, Debug, Default)]
pub struct EventRequest {
    pub title: String,
    pub location: String,
    pub description: String,
    pub all_day: bool,
    pub start_millis: Option<i64>,
    pub end_millis: Option<i64>,
    pub rule: Option<String>,
}

impl EventRequest {
    #[must_use]
    pub fn into_import(self, now: DateTime, zone: &Zone) -> Import {
        let span = self.span(now, zone);
        let repeating = self.rule.map(|rule| {
            let (schedule, _) = read_recurrence(span.as_ref()?, &[format!("RRULE:{rule}")]).ok()?;
            Some(schedule)
        });
        let is_complete = span.is_some() && !matches!(repeating, Some(None));
        let details = Details {
            title: self.title,
            description: self.description,
            location: self.location,
        };
        let schedule = repeating.flatten().or_else(|| span.map(Schedule::from));
        let event = schedule.map(|schedule| ImportedEvent { details, schedule });
        Import {
            events: event.into_iter().collect(),
            is_complete,
        }
    }

    fn span(&self, now: DateTime, zone: &Zone) -> Option<Span> {
        let [start, end] = [self.start_millis, self.end_millis]
            .map(|millis| Timestamp::from_millisecond(millis?).ok());
        let shape = if self.all_day {
            let start = start.map_or_else(|| now.date(), |start| day(start, zone));
            let next = start.saturating_add(1.day());
            Shape::AllDay {
                start,
                end: end.map_or(next, |end| day(end, zone).max(next)),
            }
        } else {
            let start = start.map_or_else(|| next_hour(now.date(), now), |start| zone.local(start));
            let end = end
                .map(|end| zone.local(end))
                .filter(|end| *end >= start)
                .unwrap_or_else(|| start.saturating_add(1.hour()));
            let [start, end] = [start, end].map(|local| Moment {
                local,
                zone: zone.clone(),
            });
            Shape::Timed { start, end }
        };
        shape.try_into().ok()
    }
}

fn day(midnight: Timestamp, zone: &Zone) -> Date {
    let in_utc = Zone::UTC.local(midnight);
    if in_utc.time() == Time::midnight() {
        in_utc.date()
    } else {
        zone.local(midnight).date()
    }
}
