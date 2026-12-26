use std::time::SystemTime;

use cap_std::fs::Metadata;

/// Something in an [`Inbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    /// Whether it is a folder.
    pub folder: bool,
    /// How many bytes a file has.
    pub bytes: u64,
    /// When it last changed, where the system says.
    pub changed: Option<SystemTime>,
}

impl Found {
    pub(super) fn of(found: &Metadata) -> Self {
        let changed = found.modified().ok().map(cap_std::time::SystemTime::into_std);
        Self { folder: found.is_dir(), bytes: if found.is_file() { found.len() } else { 0 }, changed }
    }
}
