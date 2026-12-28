use std::str::FromStr;

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(try_from = "String", into = "String")]
#[schema(value_type = String)]
pub struct Zone(TimeZone);

#[derive(Debug, thiserror::Error)]
#[error("a time zone has an IANA name such as Europe/Berlin")]
pub struct UnknownZone;

impl Zone {
    pub const UTC: Self = Self(TimeZone::UTC);

    pub(crate) fn timestamp(&self, local: DateTime) -> Result<Timestamp, jiff::Error> {
        self.0.to_timestamp(local)
    }

    #[must_use]
    pub fn local(&self, timestamp: Timestamp) -> DateTime {
        self.0.to_datetime(timestamp)
    }
}

impl FromStr for Zone {
    type Err = UnknownZone;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        TimeZone::get(name).map(Self).map_err(|_| UnknownZone)
    }
}

impl TryFrom<String> for Zone {
    type Error = UnknownZone;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        name.parse()
    }
}

impl From<Zone> for String {
    fn from(Zone(zone): Zone) -> Self {
        zone.iana_name()
            .expect("a zone found by name keeps it")
            .to_owned()
    }
}
