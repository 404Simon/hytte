mod import;
mod reader;

use std::collections::{BTreeMap, BTreeSet};

use calcard::icalendar::{ICalendar, ICalendarProperty};
use hytte_core::{Date, Schedule, Shape, Span, Zone};

use self::reader::Reader;

pub use self::import::{Import, ImportedEvent};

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

pub fn read_recurrence(
    span: &Span,
    lines: &[String],
) -> Result<(Schedule, BTreeSet<Date>), NotACalendar> {
    let (start, end, zone) = match span.shape() {
        Shape::AllDay { start, end } => (
            format!("VALUE=DATE:{}", start.strftime("%Y%m%d")),
            format!("VALUE=DATE:{}", end.strftime("%Y%m%d")),
            String::from("UTC"),
        ),
        Shape::Timed { start, end } => {
            let [start_text, end_text] = [start, end].map(|moment| {
                let zone = String::from(moment.zone.clone());
                format!("TZID={zone}:{}", moment.local.strftime("%Y%m%dT%H%M%S"))
            });
            (start_text, end_text, start.zone.clone().into())
        }
    };
    let text = format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:event\r\nDTSTART;{start}\r\nDTEND;{end}\r\n{}\r\n\
         END:VEVENT\r\nEND:VCALENDAR\r\n",
        lines.join("\r\n")
    );
    let zone = zone.parse().map_err(|_| NotACalendar)?;
    let event = Calendar::parse(&text, &zone)?
        .events
        .pop()
        .ok_or(NotACalendar)?;
    Ok((event.schedule, event.exceptions.into_keys().collect()))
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
