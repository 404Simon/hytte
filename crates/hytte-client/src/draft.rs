use hytte_api::{Audience, CalendarId, CallKind};
use hytte_core::{InvalidSpan, Moment, Repeat, SeenOccurrence, Shape, Span, When, Zone};
use hytte_ics::ImportedEvent;
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, time};

use crate::occurrence::Occurrence;

const LATEST_START: i8 = 22;

pub const USUAL_RULES: [&str; 5] = [
    "FREQ=DAILY",
    "FREQ=WEEKLY",
    "FREQ=WEEKLY;INTERVAL=2",
    "FREQ=MONTHLY",
    "FREQ=YEARLY",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub title: String,
    pub calendar: CalendarId,
    pub all_day: bool,
    pub start: DateTime,
    pub end: DateTime,
    pub repeat: Option<Repeat>,
    pub location: String,
    pub description: String,
    pub audience: Audience,
    pub guests: Vec<String>,
    pub video_call: bool,
}

impl Draft {
    #[must_use]
    pub fn new(start: DateTime, all_day: bool, calendar: CalendarId) -> Self {
        Self {
            title: String::new(),
            calendar,
            all_day,
            start,
            end: start + 1.hour(),
            repeat: None,
            location: String::new(),
            description: String::new(),
            audience: Audience::Everyone,
            guests: Vec::new(),
            video_call: false,
        }
    }

    #[must_use]
    pub fn of(occurrence: &Occurrence) -> Self {
        let Occurrence {
            source,
            seen,
            wording,
        } = occurrence;
        let event = &source.event;
        let extras = event.extras(None);
        let (start, end) = times(seen);
        Self {
            title: wording.title.clone(),
            calendar: source.calendar.id,
            all_day: seen.all_day,
            start,
            end,
            repeat: event.data.schedule.repeat().cloned(),
            location: wording.location.clone(),
            description: wording.description.clone(),
            audience: event.audience(Some(seen.date)).clone(),
            guests: extras.map_or_else(Vec::new, |extras| {
                let guests = extras.guests.iter();
                guests.map(|guest| guest.email.clone()).collect()
            }),
            video_call: extras.is_some_and(|extras| {
                let mut calls = extras.calls.iter();
                extras.call_requested || calls.any(|call| call.kind == CallKind::Video)
            }),
        }
    }

    #[must_use]
    pub fn imported(event: &ImportedEvent, calendar: CalendarId, zone: &Zone) -> Self {
        let seen = event.seen_from(zone);
        let (start, end) = times(&seen);
        Self {
            title: event.details.title.clone(),
            end,
            repeat: event.schedule.repeat().cloned(),
            location: event.details.location.clone(),
            description: event.details.description.clone(),
            ..Self::new(start, seen.all_day, calendar)
        }
    }

    pub fn add_guest(&mut self, typed: &str) {
        let email = typed.trim().to_lowercase();
        if !email.is_empty() && !self.guests.contains(&email) {
            self.guests.push(email);
        }
    }

    pub fn move_to(&mut self, start: DateTime) {
        self.end = start + self.start.duration_until(self.end);
        self.start = start;
    }

    pub fn follow(&mut self, when: When) {
        match when {
            When::Day { day } => self.move_to(day.to_datetime(self.start.time())),
            When::Times { start, end } => {
                self.all_day = false;
                self.start = start;
                self.end = end;
            }
        }
    }

    pub fn span(&self, zone: &Zone) -> Result<Span, InvalidSpan> {
        let moment = |local| Moment {
            local,
            zone: zone.clone(),
        };
        let shape = if self.all_day {
            Shape::AllDay {
                start: self.start.date(),
                end: self.end.date() + 1.day(),
            }
        } else {
            Shape::Timed {
                start: moment(self.start),
                end: moment(self.end),
            }
        };
        shape.try_into()
    }
}

const fn times(seen: &SeenOccurrence) -> (DateTime, DateTime) {
    if seen.all_day {
        (seen.first_day.at(9, 0, 0, 0), seen.last_day.at(10, 0, 0, 0))
    } else {
        (seen.start, seen.end)
    }
}

#[must_use]
pub fn next_hour(day: Date, now: DateTime) -> DateTime {
    let hour = (now.hour() + 1).min(LATEST_START);
    day.to_datetime(time(hour, 0, 0, 0))
}
