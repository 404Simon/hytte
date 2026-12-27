use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Debug, Default, Serialize, Deserialize, ToSchema)]
#[serde(try_from = "BTreeSet<i32>")]
pub struct Reminders(BTreeSet<i32>);

#[derive(Debug, thiserror::Error)]
#[error(
    "up to {} reminders, from four weeks before the start to one day after it",
    Reminders::MAX_COUNT
)]
pub struct InvalidReminders;

impl Reminders {
    const MAX_COUNT: usize = 10;
    pub const DAYS_BEFORE: i32 = 4 * 7;
    const MINUTES_BEFORE_START: RangeInclusive<i32> = -24 * 60..=Self::DAYS_BEFORE * 24 * 60;

    pub fn fall_between(&self, start: Timestamp, after: Timestamp, until: Timestamp) -> bool {
        self.0.iter().any(|minutes| {
            let time = start - SignedDuration::from_mins((*minutes).into());
            after < time && time <= until
        })
    }
}

impl TryFrom<BTreeSet<i32>> for Reminders {
    type Error = InvalidReminders;

    fn try_from(minutes: BTreeSet<i32>) -> Result<Self, Self::Error> {
        let in_range = minutes
            .iter()
            .all(|minute| Self::MINUTES_BEFORE_START.contains(minute));
        if minutes.len() > Self::MAX_COUNT || !in_range {
            return Err(InvalidReminders);
        }
        Ok(Self(minutes))
    }
}
