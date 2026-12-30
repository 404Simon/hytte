use std::num::NonZeroU32;
use std::str::FromStr;

use chrono::{Datelike, TimeZone};
use jiff::Span;
use jiff::civil::{Date, date};
use rrule::{Frequency, RRule, RRuleSet, Tz, Unvalidated};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

use crate::YEARS;
use crate::span::days_between;

const LAST_DAY: Date = date(*YEARS.end(), 12, 31);
const MAX_COUNTED_PERIODS: i32 = 10_000;
const LAST_YEAR_OF_RULES: i16 = 10_000;
const YEARS_AHEAD: i16 = LAST_YEAR_OF_RULES - *YEARS.end();
const YEARS_UNTIL_WEEKDAYS_REPEAT: i16 = 400;
const _: () = assert!(YEARS_AHEAD % YEARS_UNTIL_WEEKDAYS_REPEAT == 0);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Repeat {
    pub rule: Rule,
    pub end: RepeatEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RepeatEnd {
    Never,
    Count {
        #[schema(value_type = u32, minimum = 1)]
        count: NonZeroU32,
    },
    Until {
        date: Date,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(try_from = "String", into = "String")]
#[schema(value_type = String)]
pub struct Rule(RRule<Unvalidated>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Pattern {
    pub unit: Unit,
    pub interval: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub enum Unit {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Debug, thiserror::Error)]
pub enum InvalidRule {
    #[error(transparent)]
    Syntax(#[from] rrule::RRuleError),
    #[error("an event repeats at most once a day")]
    SeveralTimesADay,
    #[error("the end of the repetition is not part of the rule")]
    ContainsEnd,
}

impl Repeat {
    pub(crate) fn within_supported_years(self) -> Self {
        let end = if matches!(self.end, RepeatEnd::Until { date } if date > LAST_DAY) {
            RepeatEnd::Never
        } else {
            self.end
        };
        Self { end, ..self }
    }

    pub(crate) fn dates_from(
        &self,
        start: Date,
        from: Date,
    ) -> Result<impl Iterator<Item = Date> + use<>, rrule::RRuleError> {
        let mut rule = self.rule.0.clone();
        let pattern = self.rule.pattern();
        let nearby = pattern.skip(start, from.min(LAST_DAY));
        let (first, last) = match self.end {
            RepeatEnd::Never => (nearby, LAST_DAY),
            RepeatEnd::Until { date } => (nearby, date),
            RepeatEnd::Count { count } => {
                rule = rule.count(count.get());
                let periods = MAX_COUNTED_PERIODS * i32::from(pattern.interval);
                (start, pattern.unit.after(start, periods).min(LAST_DAY))
            }
        };
        let rule = rule.validate(to_rule_time(start))?;
        let dates = RRuleSet::new(to_rule_time(first)).rrule(rule).limit();
        Ok(dates
            .into_iter()
            .map_while(|date| from_rule_time(&date))
            .take_while(move |date| *date <= last)
            .skip_while(move |date| *date < from))
    }
}

impl Pattern {
    fn skip(self, start: Date, to: Date) -> Date {
        let years = i32::from(to.year()) - i32::from(start.year());
        let passed = match self.unit {
            Unit::Day => days_between(start, to),
            Unit::Week => days_between(start, to) / 7,
            Unit::Month => 12 * years + i32::from(to.month()) - i32::from(start.month()),
            Unit::Year => years,
        };
        let interval = i32::from(self.interval);
        let complete = passed.checked_div(interval).unwrap_or(0) - 1;
        if complete < 1 {
            return start;
        }
        let skipped = complete * interval;
        let first = match self.unit {
            Unit::Day | Unit::Week => start,
            Unit::Month => start.first_of_month(),
            Unit::Year => start.first_of_year(),
        };
        self.unit.after(first, skipped)
    }
}

impl Unit {
    fn after(self, date: Date, periods: i32) -> Date {
        let span = match self {
            Self::Day => Span::new().try_days(periods),
            Self::Week => Span::new().try_weeks(periods),
            Self::Month => Span::new().try_months(periods),
            Self::Year => Span::new().try_years(periods),
        };
        span.map_or(Date::MAX, |span| date.saturating_add(span))
    }
}

impl Rule {
    #[must_use]
    pub fn pattern(&self) -> Pattern {
        let unit = match self.0.get_freq() {
            Frequency::Yearly => Unit::Year,
            Frequency::Monthly => Unit::Month,
            Frequency::Weekly => Unit::Week,
            Frequency::Daily => Unit::Day,
            Frequency::Hourly | Frequency::Minutely | Frequency::Secondly => {
                unreachable!("a rule repeats at most once a day")
            }
        };
        Pattern {
            unit,
            interval: self.0.get_interval(),
        }
    }
}

impl FromStr for Rule {
    type Err = InvalidRule;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let rule: RRule<Unvalidated> = value.parse()?;
        let below_a_day = matches!(
            rule.get_freq(),
            Frequency::Hourly | Frequency::Minutely | Frequency::Secondly
        );
        let sets_time = [
            rule.get_by_hour(),
            rule.get_by_minute(),
            rule.get_by_second(),
        ]
        .iter()
        .any(|values| !values.is_empty());
        if below_a_day || sets_time {
            return Err(InvalidRule::SeveralTimesADay);
        }
        if rule.get_count().is_some() || rule.get_until().is_some() {
            return Err(InvalidRule::ContainsEnd);
        }
        Ok(Self(rule))
    }
}

impl TryFrom<String> for Rule {
    type Error = InvalidRule;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Rule> for String {
    fn from(Rule(rule): Rule) -> Self {
        rule.to_string()
    }
}

fn to_rule_time(date: Date) -> chrono::DateTime<Tz> {
    let [month, day] = [date.month(), date.day()].map(|part| u32::from(part.unsigned_abs()));
    Tz::UTC
        .with_ymd_and_hms(i32::from(YEARS_AHEAD + date.year()), month, day, 0, 0, 0)
        .single()
        .expect("every date has one midnight in UTC")
}

fn from_rule_time(date: &chrono::DateTime<Tz>) -> Option<Date> {
    Date::new(
        (date.year() - i32::from(YEARS_AHEAD)).try_into().ok()?,
        date.month().try_into().ok()?,
        date.day().try_into().ok()?,
    )
    .ok()
}
