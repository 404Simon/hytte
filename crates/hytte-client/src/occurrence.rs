use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use hytte_api::{Access, Calendar, CalendarId, EventId, Extras};
use hytte_core::{Date, Range, SeenOccurrence, Shape, Wanted, Zone};
use uuid::Uuid;

use crate::copy::{Event, LocalCopy, Project};
use crate::preferences::DevicePreferences;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OccurrenceId {
    pub event: EventId,
    pub date: Date,
}

impl fmt::Display for OccurrenceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}_{}", *self.event, self.date)
    }
}

#[derive(Debug, thiserror::Error)]
#[error("this is not the id of an event on a day")]
pub struct InvalidOccurrenceId;

impl FromStr for OccurrenceId {
    type Err = InvalidOccurrenceId;

    fn from_str(id: &str) -> Result<Self, Self::Err> {
        let (event, date) = id.split_once('_').ok_or(InvalidOccurrenceId)?;
        Ok(Self {
            event: event.parse().map_err(|_| InvalidOccurrenceId)?,
            date: date.parse().map_err(|_| InvalidOccurrenceId)?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Source {
    pub project: Arc<Project>,
    pub calendar: Arc<Calendar>,
    pub event: Arc<Event>,
}

#[derive(Clone, Debug)]
pub struct Occurrence {
    pub source: Source,
    pub seen: SeenOccurrence,
    pub wording: Wording,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wording {
    pub title: String,
    pub location: String,
    pub description: String,
}

impl Occurrence {
    pub(crate) fn new(source: Source, seen: SeenOccurrence) -> Self {
        Self {
            wording: source.event.wording(Some(seen.date)),
            source,
            seen,
        }
    }

    #[must_use]
    pub fn id(&self) -> OccurrenceId {
        OccurrenceId {
            event: self.source.event.data.id,
            date: self.seen.date,
        }
    }

    #[must_use]
    pub fn extras(&self) -> Option<&Extras> {
        self.source.event.extras(Some(self.seen.date))
    }
}

impl Source {
    #[must_use]
    pub fn is_editable(&self) -> bool {
        self.project.takes_events(&self.calendar) && !self.event.data.locked
    }

    pub(crate) fn occurrence_on(&self, date: Date, zone: &Zone) -> Option<Occurrence> {
        let event = &self.event;
        let occurrence = event.data.schedule.occurrence_on(date, &event.exceptions)?;
        Some(Occurrence::new(self.clone(), occurrence.seen_from(zone)))
    }

    pub(crate) fn closest(&self, wanted: &Wanted) -> Option<Occurrence> {
        let event = &self.event;
        let seen = event.data.schedule.closest(wanted, &event.exceptions)?;
        Some(Occurrence::new(self.clone(), seen))
    }
}

impl Event {
    #[must_use]
    pub fn wording(&self, date: Option<Date>) -> Wording {
        let changes = date.and_then(|date| {
            let mut exceptions = self.data.exceptions.iter();
            Some(&exceptions.find(|exception| exception.date == date)?.changes)
        });
        let text = |changed: Option<&hytte_api::Text>, usual: &hytte_api::Text| {
            changed.unwrap_or(usual).to_string()
        };
        Wording {
            title: text(
                changes.and_then(|changes| changes.title.as_ref()),
                &self.data.title,
            ),
            location: text(
                changes.and_then(|changes| changes.location.as_ref()),
                &self.data.location,
            ),
            description: text(
                changes.and_then(|changes| changes.description.as_ref()),
                &self.data.description,
            ),
        }
    }

    #[must_use]
    pub fn extras(&self, date: Option<Date>) -> Option<&Extras> {
        let of = |date| self.data.extras.iter().find(|extras| extras.date == date);
        of(date).or_else(|| of(None))
    }

    #[must_use]
    pub const fn is_all_day(&self) -> bool {
        matches!(self.data.schedule.span().shape(), Shape::AllDay { .. })
    }

    #[must_use]
    pub const fn repeats(&self) -> bool {
        self.data.schedule.repeats()
    }
}

impl LocalCopy {
    #[must_use]
    pub fn occurrences(
        &self,
        preferences: &DevicePreferences,
        range: &Range,
        zone: &Zone,
    ) -> Vec<Occurrence> {
        let projects = self.listed_projects();
        let shown = shown_calendars(&projects, |calendar| preferences.shows(calendar.id));
        let mut occurrences: Vec<_> = projects
            .iter()
            .flat_map(|project| shown_events(project, &shown))
            .flat_map(|source| {
                let event = &source.event;
                event
                    .data
                    .schedule
                    .occurrences(range, &event.exceptions)
                    .into_iter()
                    .map(|occurrence| occurrence.seen_from(zone))
                    .map(|seen| Occurrence::new(source.clone(), seen))
                    .collect::<Vec<_>>()
            })
            .collect();
        occurrences.sort_by(|a, b| {
            let key = |occurrence: &Occurrence| (!occurrence.seen.ribbon, occurrence.seen.start);
            key(a)
                .cmp(&key(b))
                .then_with(|| a.wording.title.cmp(&b.wording.title))
        });
        occurrences
    }

    #[must_use]
    pub fn occurrence(&self, id: OccurrenceId, zone: &Zone) -> Option<Occurrence> {
        self.source(id.event)?.occurrence_on(id.date, zone)
    }

    #[must_use]
    pub fn source(&self, id: EventId) -> Option<Source> {
        self.projects.iter().find_map(|project| {
            let event = project.events.iter().find(|event| event.data.id == id)?;
            let calendar_id = event.data.calendar_id;
            let mut calendars = project.calendars.iter();
            Some(Source {
                calendar: Arc::clone(calendars.find(|calendar| calendar.id == calendar_id)?),
                project: Arc::clone(project),
                event: Arc::clone(event),
            })
        })
    }
}

pub(crate) fn shown_calendars(
    projects: &[Arc<Project>],
    is_shown: impl Fn(&Calendar) -> bool,
) -> HashMap<CalendarId, Arc<Calendar>> {
    let mut calendars: Vec<_> = projects
        .iter()
        .flat_map(|project| {
            let personal = project.is_personal();
            project
                .calendars
                .iter()
                .map(move |calendar| (detail_of(calendar, personal), calendar))
        })
        .filter(|(_, calendar)| is_shown(calendar))
        .collect();
    calendars.sort_by_key(|(detail, _)| *detail);
    let by_source: HashMap<Uuid, _> = calendars
        .into_iter()
        .map(|(_, calendar)| {
            let subscription = calendar.subscription.as_ref();
            let source = subscription.map_or(*calendar.id, |subscription| *subscription.id);
            (source, calendar)
        })
        .collect();
    by_source
        .into_values()
        .map(|calendar| (calendar.id, Arc::clone(calendar)))
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Detail {
    Busy,
    Shared,
    Personal,
}

fn detail_of(calendar: &Calendar, personal: bool) -> Detail {
    let subscription = calendar.subscription.as_ref();
    if subscription.is_some_and(|subscription| subscription.access == Access::Busy) {
        Detail::Busy
    } else if personal {
        Detail::Personal
    } else {
        Detail::Shared
    }
}

pub(crate) fn shown_events(
    project: &Arc<Project>,
    calendars: &HashMap<CalendarId, Arc<Calendar>>,
) -> impl Iterator<Item = Source> {
    project.events.iter().filter_map(|event| {
        Some(Source {
            calendar: Arc::clone(calendars.get(&event.data.calendar_id)?),
            project: Arc::clone(project),
            event: Arc::clone(event),
        })
    })
}
