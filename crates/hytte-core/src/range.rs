use jiff::civil::Date;

use crate::{Zone, span};

#[derive(Clone, Debug)]
pub struct Range {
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
        let days = span::days_between(from, to);
        let supported = [from, to]
            .iter()
            .all(|date| span::YEARS.contains(&date.year()));
        if supported && (1..=Self::MAX_DAYS).contains(&days) {
            Ok(Self { from, to, zone })
        } else {
            Err(InvalidRange)
        }
    }

    #[must_use]
    pub const fn from(&self) -> Date {
        self.from
    }

    #[must_use]
    pub const fn to(&self) -> Date {
        self.to
    }

    pub(crate) const fn zone(&self) -> &Zone {
        &self.zone
    }
}
