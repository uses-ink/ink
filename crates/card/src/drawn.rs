use std::sync::Arc;

/// A card as it is kept: a PNG, or nothing when there can be none, so that no other build tries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawn(Arc<[u8]>);

impl Drawn {
    /// That there is none.
    pub const NONE: &'static [u8] = &[];

    /// The PNG, if there is one.
    #[must_use]
    pub fn png(self) -> Option<Arc<[u8]>> {
        (*self.0 != *Self::NONE).then_some(self.0)
    }
}

impl From<Arc<[u8]>> for Drawn {
    fn from(bytes: Arc<[u8]>) -> Self {
        Self(bytes)
    }
}
