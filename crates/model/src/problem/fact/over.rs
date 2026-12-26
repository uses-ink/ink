use crate::Size;

/// What a file holds past what it may.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Over {
    /// How much it is.
    pub size: Size,
    /// The host's limit.
    pub limit: Size,
}
