use hytte_core::{Occurrence, Schedule, SeenOccurrence, Zone};

use crate::{Calendar, Details};

#[derive(Clone, Debug)]
pub struct Import {
    pub events: Vec<ImportedEvent>,
    pub is_complete: bool,
}

#[derive(Clone, Debug)]
pub struct ImportedEvent {
    pub details: Details,
    pub schedule: Schedule,
}

impl Import {
    #[must_use]
    pub fn from_files(files: impl IntoIterator<Item = impl AsRef<str>>, zone: &Zone) -> Self {
        let mut events = Vec::new();
        let mut is_complete = true;
        for file in files {
            let Ok(calendar) = Calendar::parse(file.as_ref(), zone) else {
                is_complete = false;
                continue;
            };
            is_complete &= calendar.unreadable == 0;
            for event in calendar.events {
                is_complete &= event.exceptions.is_empty();
                events.push(ImportedEvent {
                    details: event.details,
                    schedule: event.schedule,
                });
            }
        }
        events.sort_by_key(|event| event.schedule.span().starts_at(zone));
        Self {
            events,
            is_complete,
        }
    }
}

impl ImportedEvent {
    #[must_use]
    pub fn seen_from(&self, zone: &Zone) -> SeenOccurrence {
        let span = self.schedule.span().clone();
        let date = span.first_day();
        Occurrence { date, span }.seen_from(zone)
    }
}
