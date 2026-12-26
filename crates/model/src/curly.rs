use std::fmt;

/// A curly quote where a value begins: what an editor of prose makes of a straight one, and no settings read as a quote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Curly(char);

impl Curly {
    /// The one a value begins with.
    #[must_use]
    pub fn opening(value: &str) -> Option<Self> {
        let first = value.trim_start().chars().next()?;
        matches!(first, '\u{2018}'..='\u{201f}').then_some(Self(first))
    }

    /// The one a value begins with on a line of a table whose keys are followed by `after`: that value, or the first of
    /// a list.
    #[must_use]
    pub fn on(line: &str, after: &str) -> Option<Self> {
        let item = line.trim_start().strip_prefix("- ");
        let value = line.split_once(after).map(|(_, value)| value);
        let mut values = item.into_iter().chain(value);
        values.find_map(|value| Self::opening(value.trim_start().trim_start_matches('[')))
    }
}

impl fmt::Display for Curly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is a curly quote: write a straight one, \" or '", self.0)
    }
}
