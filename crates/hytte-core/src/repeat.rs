use std::num::NonZeroU32;
use std::str::FromStr;

use chrono::{Datelike, TimeZone};
use jiff::civil::Date;
use rrule::{Frequency, RRule, RRuleSet, Tz, Unvalidated};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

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
    pub(crate) fn dates(
        &self,
        start: Date,
    ) -> Result<impl Iterator<Item = Date> + use<>, rrule::RRuleError> {
        let (count, until) = match self.end {
            RepeatEnd::Never => (None, Date::MAX),
            RepeatEnd::Count { count } => (Some(count), Date::MAX),
            RepeatEnd::Until { date } => (None, date),
        };
        let rule = match count {
            Some(count) => self.rule.0.clone().count(count.get()),
            None => self.rule.0.clone(),
        };
        let start = to_utc_midnight(start);
        let dates = RRuleSet::new(start).rrule(rule.validate(start)?).limit();
        Ok(dates
            .into_iter()
            .map_while(|date| from_utc_midnight(&date))
            .take_while(move |date| *date <= until))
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

fn to_utc_midnight(date: Date) -> chrono::DateTime<Tz> {
    let [month, day] = [date.month(), date.day()].map(|part| u32::from(part.unsigned_abs()));
    Tz::UTC
        .with_ymd_and_hms(i32::from(date.year()), month, day, 0, 0, 0)
        .single()
        .expect("every date has one midnight in UTC")
}

fn from_utc_midnight(date: &chrono::DateTime<Tz>) -> Option<Date> {
    Date::new(
        date.year().try_into().ok()?,
        date.month().try_into().ok()?,
        date.day().try_into().ok()?,
    )
    .ok()
}
