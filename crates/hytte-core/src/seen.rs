use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Time};
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

use crate::{Occurrence, Shape, Zone};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct SeenOccurrence {
    #[cfg_attr(feature = "typescript", tsify(type = "Day"))]
    pub date: Date,
    pub all_day: bool,
    pub ribbon: bool,
    #[cfg_attr(feature = "typescript", tsify(type = "Moment"))]
    pub start: DateTime,
    #[cfg_attr(feature = "typescript", tsify(type = "Moment"))]
    pub end: DateTime,
    #[cfg_attr(feature = "typescript", tsify(type = "Day"))]
    pub first_day: Date,
    #[cfg_attr(feature = "typescript", tsify(type = "Day"))]
    pub last_day: Date,
}

impl Occurrence {
    #[must_use]
    pub fn seen_from(&self, zone: &Zone) -> SeenOccurrence {
        let (all_day, start, end) = match self.span.shape() {
            Shape::AllDay { start, end } => (
                true,
                start.to_datetime(Time::midnight()),
                end.to_datetime(Time::midnight()),
            ),
            Shape::Timed { start, end } => (false, start.seen_from(zone), end.seen_from(zone)),
        };
        let ribbon = all_day || end >= start + 1.day();
        let last_day = if ribbon {
            (end - 1.nanosecond()).date()
        } else {
            start.date()
        };
        SeenOccurrence {
            date: self.date,
            all_day,
            ribbon,
            start,
            end,
            first_day: start.date(),
            last_day,
        }
    }
}
