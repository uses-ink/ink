use serde::{Deserialize, Serialize};

/// One run of this system, from its start to its end: what was written during it is there for all of it, on the disk or not
/// yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Boot(String);

impl Boot {
    /// Where Linux says which this is.
    const PLACE: &str = "/proc/sys/kernel/random/boot_id";

    /// This one; `None` on a system that does not say.
    #[must_use]
    pub fn now() -> Option<Self> {
        std::fs::read_to_string(Self::PLACE).ok().map(|text| Self(text.trim_end().to_owned()))
    }

    /// One of this name.
    #[cfg(test)]
    #[must_use]
    pub fn named(name: &str) -> Self {
        Self(name.to_owned())
    }
}
