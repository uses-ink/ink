use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::Layout;
use crate::error::Error;
use crate::kept::Kept;

/// That as many readers were answered as there may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Full {
    /// When that was last so.
    pub at: Timestamp,
    /// How many that were.
    pub all: usize,
    /// How many of them were from the one address that had most.
    pub one: usize,
}

impl Layout {
    fn full_file(&self) -> Kept<Full> {
        Kept::at(self.scratch().join("full"))
    }

    /// Keeps when there was no room for one more reader, for the commands of the host.
    ///
    /// # Errors
    /// When it cannot be written.
    pub fn publish_full(&self, full: &Full) -> exn::Result<(), Error> {
        self.full_file().replace(full)
    }

    /// When there last was no room for one more reader; `None` when there always was.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn full(&self) -> exn::Result<Option<Full>, Error> {
        self.full_file().read()
    }
}
