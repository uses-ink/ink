use std::time::Duration;

/// What one push may take.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The most bytes all pushes of a writer may take together.
    pub bytes: u64,
    /// The most bytes a client may say before what it packed.
    pub said: usize,
    /// The most notes on what came of it.
    pub notes: usize,
    /// The longest wait for the next piece from the client, and for all that the process that reads it has to say.
    pub wait: Duration,
    /// The longest a client may take to send a push.
    pub whole: Duration,
}
