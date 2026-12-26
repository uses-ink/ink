use crate::Severity;

/// Notes on a file past those a host keeps, which are only counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct More {
    /// Those to act on.
    pub warnings: usize,
    /// The others.
    pub notes: usize,
}

impl More {
    /// How many there are.
    #[must_use]
    pub fn count(self) -> usize {
        self.warnings + self.notes
    }

    pub(super) fn add(&mut self, severity: Severity) {
        match severity {
            Severity::Warning => self.warnings += 1,
            Severity::Note => self.notes += 1,
        }
    }
}
