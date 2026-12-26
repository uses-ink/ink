use crate::Near;

/// Something written that names nothing, and what was probably meant.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Guess {
    /// It as written.
    pub written: String,
    /// What was probably meant.
    pub near: Near,
}
