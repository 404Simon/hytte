use hytte_core::Zone;
use jiff::tz::TimeZone;

#[must_use]
pub fn own_zone() -> Zone {
    TimeZone::system()
        .iana_name()
        .and_then(|name| name.parse().ok())
        .unwrap_or(Zone::UTC)
}
