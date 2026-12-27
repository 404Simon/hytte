use std::collections::BTreeMap;
use std::num::NonZeroU32;

use jiff::ToSpan;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

use crate::{Range, Repeat, RepeatEnd, Span};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(try_from = "Parts")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
#[cfg_attr(feature = "typescript", tsify(type = "Schemas[\"Schedule\"]"))]
pub struct Schedule {
    span: Span,
    repeat: Option<Repeat>,
}

#[derive(Deserialize)]
struct Parts {
    span: Span,
    repeat: Option<Repeat>,
}

#[derive(Debug, thiserror::Error)]
pub enum InvalidSchedule {
    #[error(transparent)]
    Rule(#[from] rrule::RRuleError),
    #[error("the repetition does not include the first day")]
    StartNotInRepeat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Exception {
    Cancelled,
    Moved(Span),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub date: Date,
    pub span: Span,
}

impl Schedule {
    pub fn new(span: Span, repeat: Option<Repeat>) -> Result<Self, InvalidSchedule> {
        if let Some(repeat) = &repeat {
            let start = span.first_day();
            if repeat.dates(start)?.next() != Some(start) {
                return Err(InvalidSchedule::StartNotInRepeat);
            }
        }
        Ok(Self { span, repeat })
    }

    pub fn from_first_match(span: &Span, repeat: Repeat) -> Result<Self, InvalidSchedule> {
        let first = repeat
            .dates(span.first_day())?
            .next()
            .ok_or(InvalidSchedule::StartNotInRepeat)?;
        Self::new(span.starting_on(first), Some(repeat))
    }

    #[must_use]
    pub const fn span(&self) -> &Span {
        &self.span
    }

    #[must_use]
    pub const fn repeat(&self) -> Option<&Repeat> {
        self.repeat.as_ref()
    }

    #[must_use]
    pub const fn repeats(&self) -> bool {
        self.repeat.is_some()
    }

    #[must_use]
    pub fn is_over(&self, today: Date) -> bool {
        let length = self.span.last_day() - self.span.first_day();
        !self.dates().any(|date| date + length >= today)
    }

    #[must_use]
    pub fn repeats_on(&self, date: Date) -> bool {
        self.repeats() && self.includes(date)
    }

    #[must_use]
    pub fn occurrence_on(
        &self,
        date: Date,
        exceptions: &BTreeMap<Date, Exception>,
    ) -> Option<Occurrence> {
        let span = match exceptions.get(&date) {
            Some(Exception::Cancelled) => return None,
            Some(Exception::Moved(span)) => span.clone(),
            None => self.span.starting_on(date),
        };
        self.includes(date).then_some(Occurrence { date, span })
    }

    #[must_use]
    pub fn next_occurrence(&self, today: Date) -> Occurrence {
        let date = self
            .dates()
            .find(|date| *date >= today)
            .or_else(|| self.dates().last())
            .unwrap_or_else(|| self.span.first_day());
        Occurrence {
            date,
            span: self.span.starting_on(date),
        }
    }

    #[must_use]
    pub fn occurrences(
        &self,
        range: &Range,
        exceptions: &BTreeMap<Date, Exception>,
    ) -> Vec<Occurrence> {
        let margin = 2.days();
        let length = self.span.last_day() - self.span.first_day();
        let earliest = range.from() - length - margin;
        let latest = range.to() + margin;
        let regular = self
            .dates()
            .skip_while(|date| *date < earliest)
            .take_while(|date| *date <= latest)
            .filter(|date| !exceptions.contains_key(date))
            .map(|date| Occurrence {
                date,
                span: self.span.starting_on(date),
            });
        let moved = exceptions
            .iter()
            .filter_map(|(date, exception)| match exception {
                Exception::Cancelled => None,
                Exception::Moved(span) => Some(Occurrence {
                    date: *date,
                    span: span.clone(),
                }),
            });
        regular
            .chain(moved)
            .filter(|occurrence| occurrence.span.overlaps(range))
            .collect()
    }

    #[must_use]
    pub fn split(&self, date: Date) -> Option<(Self, Self)> {
        let repeat = self.repeat.as_ref()?;
        let before = self.dates().take_while(|other| *other < date).count();
        if self.dates().nth(before) != Some(date) {
            return None;
        }
        let passed = NonZeroU32::new(before.try_into().ok()?)?;
        let (first_end, second_end) = match repeat.end {
            RepeatEnd::Count { count } => (
                RepeatEnd::Count { count: passed },
                RepeatEnd::Count {
                    count: NonZeroU32::new(count.get() - passed.get())?,
                },
            ),
            end @ (RepeatEnd::Never | RepeatEnd::Until { .. }) => (
                RepeatEnd::Until {
                    date: date.yesterday().ok()?,
                },
                end,
            ),
        };
        let part = |span, end| Self {
            span,
            repeat: Some(Repeat {
                rule: repeat.rule.clone(),
                end,
            }),
        };
        Some((
            part(self.span.clone(), first_end),
            part(self.span.starting_on(date), second_end),
        ))
    }

    pub fn moved(&self, date: Date, span: &Span) -> Result<Self, InvalidSchedule> {
        let first_day = self.span.first_day() + (span.first_day() - date);
        Self::new(span.starting_on(first_day), self.repeat.clone())
    }

    fn includes(&self, date: Date) -> bool {
        self.dates().find(|other| *other >= date) == Some(date)
    }

    fn dates(&self) -> Box<dyn Iterator<Item = Date>> {
        let start = self.span.first_day();
        match &self.repeat {
            None => Box::new(std::iter::once(start)),
            Some(repeat) => Box::new(
                repeat
                    .dates(start)
                    .expect("a schedule only holds rules that fit its start"),
            ),
        }
    }
}

impl From<Span> for Schedule {
    fn from(span: Span) -> Self {
        Self { span, repeat: None }
    }
}

impl TryFrom<Parts> for Schedule {
    type Error = InvalidSchedule;

    fn try_from(Parts { span, repeat }: Parts) -> Result<Self, Self::Error> {
        Self::new(span, repeat)
    }
}
