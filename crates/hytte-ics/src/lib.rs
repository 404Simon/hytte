mod reader;

use std::collections::BTreeMap;

use calcard::icalendar::{ICalendar, ICalendarProperty};
use hytte_core::{Date, Schedule, Span, Zone};

use self::reader::Reader;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calendar {
    pub name: Option<String>,
    pub events: Vec<Event>,
    pub unreadable: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub key: Key,
    pub details: Details,
    pub busy: bool,
    pub schedule: Schedule,
    pub exceptions: BTreeMap<Date, Exception>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub uid: String,
    pub occurrence: Option<Date>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Details {
    pub title: String,
    pub description: String,
    pub location: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Exception {
    Cancelled,
    Changed { details: Details, span: Span },
}

#[derive(Debug, thiserror::Error)]
#[error("the text is not a complete iCalendar file")]
pub struct NotACalendar;

impl Calendar {
    pub fn parse(text: &str, floating: &Zone) -> Result<Self, NotACalendar> {
        let text = text.trim_start_matches('\u{feff}').trim();
        let has_end = text
            .lines()
            .next_back()
            .is_some_and(|line| line.trim().eq_ignore_ascii_case("END:VCALENDAR"));
        if !has_end {
            return Err(NotACalendar);
        }
        let file = ICalendar::parse(text).map_err(|_| NotACalendar)?;
        let (events, unreadable) = Reader::new(&file, floating).read();
        Ok(Self {
            name: name(&file),
            events,
            unreadable,
        })
    }
}

fn name(file: &ICalendar) -> Option<String> {
    let calendar = file.components.first()?;
    [
        ICalendarProperty::Name,
        ICalendarProperty::Other("X-WR-CALNAME".to_owned()),
    ]
    .iter()
    .find_map(|property| calendar.property(property)?.values.first()?.as_text())
    .map(str::to_owned)
}
