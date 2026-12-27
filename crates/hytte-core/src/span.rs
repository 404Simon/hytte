use std::ops::RangeInclusive;

use jiff::Timestamp;
use jiff::civil::{Date, DateTime, Time};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

use crate::{Range, Zone};

pub const YEARS: RangeInclusive<i16> = 1600..=2400;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(try_from = "Shape", into = "Shape")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
#[cfg_attr(feature = "typescript", tsify(type = "Schemas[\"Span\"]"))]
pub struct Span(Shape);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Shape {
    AllDay { start: Date, end: Date },
    Timed { start: Moment, end: Moment },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Moment {
    #[schema(value_type = String, format = "local-date-time")]
    pub local: DateTime,
    pub zone: Zone,
}

#[derive(Debug, thiserror::Error)]
pub enum InvalidSpan {
    #[error("the end is before the start")]
    EndBeforeStart,
    #[error("the year is not between {} and {}", YEARS.start(), YEARS.end())]
    UnsupportedYear,
}

impl Span {
    #[must_use]
    pub const fn shape(&self) -> &Shape {
        &self.0
    }

    #[must_use]
    pub fn first_day(&self) -> Date {
        match &self.0 {
            Shape::AllDay { start, .. } => *start,
            Shape::Timed { start, .. } => start.local.date(),
        }
    }

    #[must_use]
    pub fn last_day(&self) -> Date {
        match &self.0 {
            Shape::AllDay { end, .. } => *end,
            Shape::Timed { end, .. } => end.local.date(),
        }
    }

    #[must_use]
    pub fn starting_on(&self, date: Date) -> Self {
        let offset = date - self.first_day();
        let shift = |moment: &Moment| Moment {
            local: moment.local + offset,
            zone: moment.zone.clone(),
        };
        Self(match &self.0 {
            Shape::AllDay { start, end } => Shape::AllDay {
                start: *start + offset,
                end: *end + offset,
            },
            Shape::Timed { start, end } => Shape::Timed {
                start: shift(start),
                end: shift(end),
            },
        })
    }

    #[must_use]
    pub fn starts_at(&self, zone: &Zone) -> Timestamp {
        match &self.0 {
            Shape::AllDay { start, .. } => timestamp(start.to_datetime(Time::midnight()), zone),
            Shape::Timed { start, .. } => start.timestamp(),
        }
    }

    #[must_use]
    pub fn overlaps(&self, range: &Range) -> bool {
        match &self.0 {
            Shape::AllDay { start, end } => *start < range.to() && *end > range.from(),
            Shape::Timed { start, end } => {
                let midnight =
                    |date: Date| timestamp(date.to_datetime(Time::midnight()), range.zone());
                let (from, to) = (midnight(range.from()), midnight(range.to()));
                let start = start.timestamp();
                start < to && (start >= from || end.timestamp() > from)
            }
        }
    }
}

impl Moment {
    #[must_use]
    pub fn timestamp(&self) -> Timestamp {
        timestamp(self.local, &self.zone)
    }

    #[must_use]
    pub fn seen_from(&self, zone: &Zone) -> DateTime {
        zone.local(self.timestamp())
    }
}

impl TryFrom<Shape> for Span {
    type Error = InvalidSpan;

    fn try_from(shape: Shape) -> Result<Self, Self::Error> {
        let span = Self(shape);
        if ![span.first_day(), span.last_day()]
            .iter()
            .all(|date| YEARS.contains(&date.year()))
        {
            return Err(InvalidSpan::UnsupportedYear);
        }
        let ordered = match &span.0 {
            Shape::AllDay { start, end } => start < end,
            Shape::Timed { start, end } => start.timestamp() <= end.timestamp(),
        };
        if ordered {
            Ok(span)
        } else {
            Err(InvalidSpan::EndBeforeStart)
        }
    }
}

impl From<Span> for Shape {
    fn from(Span(shape): Span) -> Self {
        shape
    }
}

fn timestamp(local: DateTime, zone: &Zone) -> Timestamp {
    zone.timestamp(local)
        .expect("supported years have a timestamp")
}

pub(crate) fn days_between(from: Date, to: Date) -> i32 {
    (to - from).get_days()
}
