use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

/// How often, as people write it: `30/m` is thirty a minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate(pub NonZeroU32);

/// Why a text is no [`Rate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RateError {
    #[error("say it by the minute, like 30/m")]
    Minute,
}

impl Rate {
    const MINUTE: &str = "/m";
}

impl FromStr for Rate {
    type Err = RateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let count = text.strip_suffix(Self::MINUTE).and_then(|count| count.parse().ok());
        count.map(Self).ok_or(RateError::Minute)
    }
}

impl fmt::Display for Rate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.0, Self::MINUTE)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::{Rate, RateError};

    #[test]
    fn a_rate_is_by_the_minute_and_more_than_none() {
        let thirty = NonZeroU32::new(30).map(Rate);
        assert_eq!("30/m".parse().ok(), thirty);
        assert_eq!(thirty.map(|rate| rate.to_string()).as_deref(), Some("30/m"));
        for text in ["", "30", "0/m", "30/s", "/m", "-1/m"] {
            assert_eq!(text.parse::<Rate>(), Err(RateError::Minute), "{text}");
        }
    }
}
