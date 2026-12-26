use std::str::FromStr;
use std::time::Duration;

use jiff::SignedDuration;

/// A length of time, as people write it: `90s`, `10m`, `1h 30m`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Time(pub Duration);

/// Why a text is no [`Time`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TimeError {
    #[error("a time is a number with its unit, like 90s, 10m or 1h")]
    Unit,
    #[error("no time at all is not enough")]
    Zero,
}

impl Time {
    /// Reads one that is longer than nothing.
    pub fn some(text: &str) -> Result<Self, TimeError> {
        text.parse().and_then(|time: Self| if time.0.is_zero() { Err(TimeError::Zero) } else { Ok(time) })
    }
}

impl FromStr for Time {
    type Err = TimeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let read = text.parse::<SignedDuration>().map_err(|_| TimeError::Unit)?;
        Duration::try_from(read).map(Self).map_err(|_| TimeError::Unit)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Time, TimeError};

    #[test]
    fn a_time_has_a_unit() {
        for (text, seconds) in [("90s", 90), ("10m", 600), ("1h 30m", 5400), ("1h30m", 5400), ("0s", 0)] {
            assert_eq!(text.parse(), Ok(Time(Duration::from_secs(seconds))), "{text}");
        }
        for text in ["", "10", "-5s", "5s ago", "soon", "10 bananas"] {
            assert_eq!(text.parse::<Time>(), Err(TimeError::Unit), "{text}");
        }
        assert_eq!(Time::some("0s"), Err(TimeError::Zero));
    }
}
