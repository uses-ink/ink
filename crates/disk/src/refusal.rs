use exn::Exn;
use model::{Blame, Coded as _, PathError, Visible, Why};

use crate::error::Error;

/// Why something that was sent is not in the folder, whichever way it came.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The folder does not take it.
    #[error(transparent)]
    Kept(#[from] Error),
    /// Nothing can have its name.
    #[error("{}: {why}", Visible::line(name))]
    Name {
        /// Its name, as sent.
        name: String,
        /// What is wrong with it.
        why: PathError,
    },
}

impl Refusal {
    /// Of an error with its causes, which are for whoever runs this machine: the writer can do nothing about them.
    #[must_use]
    pub fn of(error: &Exn<Error>) -> Self {
        // A full disk is told of where it is found, once.
        if error.blame() == Blame::Machine && **error != Error::Short {
            tracing::error!(error = %Why::of(error), "the disk did not do what it should");
        }
        Self::Kept(Error::clone(error))
    }
}
