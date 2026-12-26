use super::Variant;

/// How a feed shows a picture.
#[derive(Debug, Clone, Default)]
pub enum Mailed {
    /// As it was sent.
    #[default]
    Sent,
    /// As a JPEG, for programs that know no newer kind, or in place of one wider than it is worth.
    Copy(Variant),
    /// As its words, which lead to its page: it is wider than the widest copy and ink can make no copy of it.
    Words,
}

impl Mailed {
    /// The copy, when the feed shows one.
    #[must_use]
    pub fn copy(&self) -> Option<&Variant> {
        match self {
            Self::Copy(copy) => Some(copy),
            Self::Sent | Self::Words => None,
        }
    }
}
