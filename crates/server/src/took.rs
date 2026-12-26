use std::fmt;
use std::time::Duration;

use jiff::SignedDuration;

/// How long something took, in the whole milliseconds the log counts in. JSON has no number as long as those of
/// [`Duration::as_millis`], which come out as text.
pub fn ms(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

/// How long something took, as a writer is told.
pub struct Took(pub Duration);

impl fmt::Display for Took {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = self.0.as_secs_f64();
        if seconds < 1.0 { write!(f, "{:.1} ms", seconds * 1e3) } else { write!(f, "{seconds:.1} s") }
    }
}

/// How long ago something was, in the largest unit it fills: nobody asks for the minutes of last week.
pub struct Ago(pub SignedDuration);

impl fmt::Display for Ago {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let whole = [(self.0.as_hours() / 24, "day"), (self.0.as_hours(), "hour"), (self.0.as_mins(), "minute")];
        match whole.into_iter().find(|(many, _)| *many > 0) {
            Some((1, unit)) => write!(f, "1 {unit} ago"),
            Some((many, unit)) => write!(f, "{many} {unit}s ago"),
            None => f.write_str("just now"),
        }
    }
}

/// How long something is good for, in the largest unit it fills.
pub struct Within(pub Duration);

impl fmt::Display for Within {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = self.0.as_secs();
        let whole = [(seconds / 3600, "hour"), (seconds / 60, "minute")];
        match whole.into_iter().find(|(many, _)| *many > 0).unwrap_or((seconds, "second")) {
            (1, unit) => write!(f, "1 {unit}"),
            (many, unit) => write!(f, "{many} {unit}s"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use jiff::SignedDuration;

    use super::{Ago, Took, Within};

    #[test]
    fn what_is_long_ago_is_told_in_the_largest_unit_it_fills() {
        let told = |minutes| Ago(SignedDuration::from_mins(minutes)).to_string();
        let minutes = [-5, 0, 1, 59, 60, 60 * 47, 60 * 48];
        let words = ["just now", "just now", "1 minute ago", "59 minutes ago", "1 hour ago", "1 day ago", "2 days ago"];
        assert_eq!(minutes.map(told), words);
    }

    #[test]
    fn what_something_is_good_for_is_told_in_whole_units() {
        let told = |seconds| Within(Duration::from_secs(seconds)).to_string();
        let words = ["1 second", "59 seconds", "1 minute", "10 minutes", "2 hours"];
        assert_eq!([1, 59, 60, 600, 7200].map(told), words);
    }

    #[test]
    fn what_is_short_is_told_in_a_smaller_unit() {
        let told = |micros| Took(Duration::from_micros(micros)).to_string();
        assert_eq!([told(912), told(23_440), told(1_250_000)], ["0.9 ms", "23.4 ms", "1.2 s"]);
    }
}
