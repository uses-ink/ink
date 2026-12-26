use std::ops::Range;

use super::raw::{Placed, Raw};

/// A value of the table, with the text it was typed in.
pub(super) struct Read<'a, S> {
    pub(super) placed: &'a Placed<S, Raw<S>>,
    pub(super) text: &'a str,
}

impl<S> Clone for Read<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Read<'_, S> {}

impl<S> Read<'_, S> {
    /// The value as one word or line: a number or a flag as it was typed, so `1.10` stays that.
    pub(super) fn word(self) -> Option<String> {
        match &self.placed.value {
            Raw::Text(text) => Some(text.clone()),
            Raw::Stamp(stamp) => Some(stamp.to_string()),
            Raw::Flag(_) | Raw::Number => self.text.get(self.placed.typed.clone()).map(str::to_owned),
            Raw::Empty | Raw::List(_) | Raw::Table => None,
        }
    }

    /// The value as a note names it.
    pub(super) fn shown(self) -> String {
        let kind = match self.placed.value {
            Raw::List(_) => "a list",
            Raw::Table => "a table",
            _ => "nothing",
        };
        self.word().unwrap_or_else(|| kind.to_owned())
    }

    /// The bytes it covers. YAML says only where a list or a table opens, which is then taken to reach the end
    /// of its line.
    pub(super) fn range(self) -> Range<usize> {
        let at = self.placed.at.clone();
        let opening = matches!(self.placed.value, Raw::List(_) | Raw::Table) && at.len() <= 1;
        let rest = self.text.get(at.start..).filter(|_| opening).and_then(|rest| rest.lines().next());
        rest.map_or(at.clone(), |line| at.start..at.start + line.trim_end().len())
    }
}
