use std::collections::BTreeSet;
use std::ops::RangeInclusive;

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
    const MINUTES_BEFORE_START: RangeInclusive<i32> = -24 * 60..=4 * 7 * 24 * 60;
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
