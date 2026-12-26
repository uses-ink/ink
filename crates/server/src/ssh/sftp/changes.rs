use disk::{Refusal, Tally};
use model::Path;

/// What a session has done to the folder so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    /// How many changes there were.
    pub count: u64,
    /// How many writes to files not whole yet.
    pub writes: u64,
    /// How many files are open for writing now.
    pub writing: usize,
    /// Whether a file was sent whole.
    pub sent: bool,
    /// What was refused and why.
    pub tally: Tally<Note>,
}

/// What there is to say of what was sent.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Note {
    /// The folder does not take it.
    #[error(transparent)]
    Refused(#[from] Refusal),
    /// The session ended in the middle of it.
    #[error("{0} was cut off, so it is not kept")]
    Cut(Path),
}

impl Changes {
    /// None so far, of which no more than `notes` will be told.
    pub fn new(notes: usize) -> Self {
        Self { count: 0, writes: 0, writing: 0, sent: false, tally: Tally::new(notes) }
    }
}
