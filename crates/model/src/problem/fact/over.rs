use std::fmt;

use crate::Size;

/// What a file holds past what it may.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Over {
    /// How much it is.
    pub size: Size,
    /// The host's limit.
    pub limit: Size,
}

impl Over {
    pub(in crate::problem) fn of_file(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is more than the {} one file may hold", self.size, self.limit)
    }

    pub(in crate::problem) fn of_settings(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of settings is more than the {} one file may hold", self.size, self.limit)
    }
}
