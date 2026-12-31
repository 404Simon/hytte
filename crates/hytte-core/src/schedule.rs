use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::num::NonZeroU32;

use jiff::ToSpan;
use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

use crate::{Range, Repeat, RepeatEnd, SeenOccurrence, Span, Zone};

const ZONE_MARGIN_DAYS: i32 = 2;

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

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Wanted {
    #[cfg_attr(feature = "typescript", tsify(type = "Day | null"))]
    pub from: Option<Date>,
    #[cfg_attr(feature = "typescript", tsify(type = "Day | null"))]
    pub to: Option<Date>,
    #[cfg_attr(feature = "typescript", tsify(type = "Day[]"))]
    pub except: Vec<Date>,
    #[cfg_attr(feature = "typescript", tsify(type = "Moment"))]
    pub now: DateTime,
    #[cfg_attr(feature = "typescript", tsify(type = "string"))]
    pub zone: Zone,
}

impl Schedule {
    pub fn new(span: Span, repeat: Option<Repeat>) -> Result<Self, InvalidSchedule> {
        let repeat = repeat.map(Repeat::within_supported_years);
        if let Some(repeat) = &repeat {
            let start = span.first_day();
            if repeat.dates_from(start, start)?.next() != Some(start) {
                return Err(InvalidSchedule::StartNotInRepeat);
            }
        }
        Ok(Self { span, repeat })
    }

    pub fn from_first_match(span: &Span, repeat: Repeat) -> Result<Self, InvalidSchedule> {
        let start = span.first_day();
        let first = repeat
            .dates_from(start, start)?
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
        self.dates_from(today - length).next().is_none()
    }

    #[must_use]
    pub fn repeats_on(&self, date: Date) -> bool {
        self.repeats() && self.includes(date)
    }

    #[must_use]
    pub fn repeats_on_any(&self, dates: BTreeSet<Date>) -> BTreeSet<Date> {
        let (Some(repeat), Some(&last)) = (&self.repeat, dates.last()) else {
            return BTreeSet::new();
        };
        if matches!(repeat.end, RepeatEnd::Count { .. }) {
            return self
                .dates()
                .take_while(|date| *date <= last)
                .filter(|date| dates.contains(date))
                .collect();
        }
        let mut repeated = BTreeSet::new();
        let mut next = None;
        for date in dates {
            if next < Some(date) {
                next = self.dates_from(date).next();
            }
            if next.is_none() {
                break;
            }
            if next == Some(date) {
                repeated.insert(date);
            }
        }
        repeated
    }

    #[must_use]
    pub fn occurrence_on(
        &self,
        date: Date,
        exceptions: &BTreeMap<Date, Exception>,
    ) -> Option<Occurrence> {
        if !self.includes(date) {
            return None;
        }
        let span = match exceptions.get(&date) {
            Some(Exception::Cancelled) => return None,
            Some(Exception::Moved(span)) => span.clone(),
            None => self.span.starting_on(date),
        };
        Some(Occurrence { date, span })
    }

    #[must_use]
    pub fn next_occurrence(&self, today: Date) -> Occurrence {
        let date = self
            .dates_from(today)
            .next()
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
        let earliest = self.earliest(range.from());
        let latest = range.to() + ZONE_MARGIN_DAYS.days();
        let regular = self
            .dates_from(earliest)
            .take_while(|date| *date <= latest)
            .filter(|date| !exceptions.contains_key(date))
            .map(|date| Occurrence {
                date,
                span: self.span.starting_on(date),
            });
        regular
            .chain(moved(exceptions))
            .filter(|occurrence| occurrence.span.overlaps(range))
            .collect()
    }

    #[must_use]
    pub fn closest(
        &self,
        wanted: &Wanted,
        exceptions: &BTreeMap<Date, Exception>,
    ) -> Option<SeenOccurrence> {
        let Wanted {
            from,
            to,
            except,
            now,
            zone,
        } = wanted;
        let is_wanted = |date: &Date| !exceptions.contains_key(date) && !except.contains(date);
        let early_enough = |seen: &SeenOccurrence| to.is_none_or(|to| seen.first_day <= to);
        let late_enough = |seen: &SeenOccurrence| from.is_none_or(|from| seen.last_day >= from);
        let is_next = |seen: &SeenOccurrence| from.is_some() || seen.end > *now;
        let regular = |dates: Box<dyn Iterator<Item = Date>>| {
            dates
                .filter(is_wanted)
                .map(|date| {
                    let span = self.span.starting_on(date);
                    Occurrence { date, span }.seen_from(zone)
                })
                .take_while(early_enough)
                .filter(late_enough)
        };
        let moved: Vec<_> = moved(exceptions)
            .filter(|occurrence| !except.contains(&occurrence.date))
            .map(|occurrence| occurrence.seen_from(zone))
            .filter(|seen| early_enough(seen) && late_enough(seen))
            .collect();
        let earliest = self.earliest(from.unwrap_or_else(|| now.date()));
        regular(self.dates_from(earliest))
            .find(is_next)
            .into_iter()
            .chain(moved.iter().filter(|seen| is_next(seen)).cloned())
            .min_by_key(|seen| seen.start)
            .or_else(|| {
                regular(self.dates())
                    .chain(moved.iter().cloned())
                    .max_by_key(|seen| seen.start)
            })
    }

    #[must_use]
    pub fn split(&self, date: Date) -> Option<(Self, Self)> {
        let repeat = self.repeat.as_ref()?;
        if date <= self.span.first_day() || !self.includes(date) {
            return None;
        }
        let (first_end, second_end) = match repeat.end {
            RepeatEnd::Count { count } => {
                let passed = self.dates().take_while(|other| *other < date).count();
                let passed = NonZeroU32::new(passed.try_into().ok()?)?;
                let left = NonZeroU32::new(count.get() - passed.get())?;
                (
                    RepeatEnd::Count { count: passed },
                    RepeatEnd::Count { count: left },
                )
            }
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

    fn earliest(&self, day: Date) -> Date {
        let length = self.span.last_day() - self.span.first_day();
        day - length - ZONE_MARGIN_DAYS.days()
    }

    fn includes(&self, date: Date) -> bool {
        self.dates_from(date).next() == Some(date)
    }

    fn dates(&self) -> Box<dyn Iterator<Item = Date>> {
        self.dates_from(self.span.first_day())
    }

    fn dates_from(&self, from: Date) -> Box<dyn Iterator<Item = Date>> {
        let start = self.span.first_day();
        match &self.repeat {
            None => Box::new(iter::once(start).filter(move |date| *date >= from)),
            Some(repeat) => Box::new(
                repeat
                    .dates_from(start, from)
                    .expect("a schedule only holds rules that fit its start"),
            ),
        }
    }
}

fn moved(exceptions: &BTreeMap<Date, Exception>) -> impl Iterator<Item = Occurrence> {
    exceptions
        .iter()
        .filter_map(|(date, exception)| match exception {
            Exception::Cancelled => None,
            Exception::Moved(span) => Some(Occurrence {
                date: *date,
                span: span.clone(),
            }),
        })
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
