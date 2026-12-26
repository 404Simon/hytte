use jiff::civil::Date;
use serde::Deserialize;

use crate::{Zone, span};

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "Bounds")]
pub struct Range(Bounds);

#[derive(Clone, Debug, Deserialize)]
struct Bounds {
    from: Date,
    to: Date,
    zone: Zone,
}

#[derive(Debug, thiserror::Error)]
#[error("a range covers 1 to {} days", Range::MAX_DAYS)]
pub struct InvalidRange;

impl Range {
    const MAX_DAYS: i32 = 366;

    pub fn new(from: Date, to: Date, zone: Zone) -> Result<Self, InvalidRange> {
        Bounds { from, to, zone }.try_into()
    }

    #[must_use]
    pub const fn from(&self) -> Date {
        self.0.from
    }

    #[must_use]
    pub const fn to(&self) -> Date {
        self.0.to
    }

    pub(crate) const fn zone(&self) -> &Zone {
        &self.0.zone
    }
}

impl TryFrom<Bounds> for Range {
    type Error = InvalidRange;

    fn try_from(bounds: Bounds) -> Result<Self, Self::Error> {
        let days = span::days_between(bounds.from, bounds.to);
        let supported = [bounds.from, bounds.to]
            .iter()
            .all(|date| span::YEARS.contains(&date.year()));
        if supported && (1..=Self::MAX_DAYS).contains(&days) {
            Ok(Self(bounds))
        } else {
            Err(InvalidRange)
        }
    }
}
