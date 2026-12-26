use std::str::FromStr;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::{Offset, TimeZone, TimeZoneDatabase};

/// Where a day begins: a time zone by its IANA name, `Europe/Berlin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zone(TimeZone);

/// A text that names no time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a time zone")]
pub struct ZoneError;

impl Zone {
    /// The one that is none of anyone's.
    pub const UTC: Self = Self(TimeZone::UTC);

    /// The day it is there at `now`.
    #[must_use]
    pub fn day(&self, now: Timestamp) -> Date {
        now.to_zoned_datetime(self.0.clone()).date()
    }

    /// When a day begins there; `None` for one past all time ink can tell.
    #[must_use]
    pub fn start(&self, day: Date) -> Option<Timestamp> {
        day.to_zoned_datetime(self.0.clone()).ok().map(|start| start.timestamp())
    }

    /// The same moment as a feed says it, with the offset there, so that the day read is the day written.
    #[must_use]
    pub fn opening(&self, day: Date) -> Option<String> {
        let start = day.to_zoned_datetime(self.0.clone()).ok()?;
        let far = start.offset() != Offset::UTC;
        Some(if far { start.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string() } else { start.timestamp().to_string() })
    }
}

impl FromStr for Zone {
    type Err = ZoneError;

    /// Zones come from ink's own copy: a confined build cannot read the system's, and two systems may differ.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        TimeZoneDatabase::bundled().get(name).map(Self).or(Err(ZoneError))
    }
}

#[cfg(test)]
mod tests {
    use super::{Zone, ZoneError};

    #[test]
    fn a_day_begins_when_it_does_there() {
        let now = "2026-12-24T23:30:00Z".parse().unwrap();
        let berlin: Zone = "Europe/Berlin".parse().unwrap();
        assert_eq!(Zone::UTC.day(now).to_string(), "2026-12-24");
        assert_eq!(berlin.day(now).to_string(), "2026-12-25");
        assert_eq!(berlin.start(berlin.day(now)).unwrap().to_string(), "2026-12-24T23:00:00Z");
        assert_eq!("UTC".parse(), Ok(Zone::UTC));
        assert_eq!("Europe/Nowhere".parse::<Zone>(), Err(ZoneError));
        assert_eq!(berlin.start(jiff::civil::Date::MAX), None);
        assert_eq!(berlin.opening(berlin.day(now)).unwrap(), "2026-12-25T00:00:00+01:00");
        assert_eq!(Zone::UTC.opening(Zone::UTC.day(now)).unwrap(), "2026-12-24T00:00:00Z");
    }
}
