use model::{Size, Visible};
use serde::{Deserialize, Serialize};

use crate::step::Step;

/// What there is to say of what was pushed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Note {
    /// It is not taken.
    #[error(transparent)]
    Refused(#[from] disk::Refusal),
    /// Something ink does not keep.
    #[error("{} {why}", Visible::line(name))]
    Left {
        /// Its name, as pushed.
        name: String,
        /// Why.
        why: Left,
    },
}

/// Why something in a commit is not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "lowercase")]
pub enum Left {
    /// It is a link.
    #[error("is a link, which ink does not keep")]
    Link,
    /// It is a commit of another repository.
    #[error("is another repository, which ink does not fetch")]
    Module,
    /// It is too large.
    #[error("is larger than the {} a file may be", Size(*limit))]
    Big {
        /// The most bytes of a file.
        limit: u64,
    },
    /// It stands for a file that is kept elsewhere.
    #[error("is kept by Git LFS, and only its place was pushed")]
    Lfs,
    /// Its name is no text.
    #[error("has a name that is not UTF-8")]
    Name,
    /// Its name is longer than any that can be opened. What is said of it is the start.
    #[error("has a path of more than {} bytes, which no system opens; give its folders shorter names", Step::NAME)]
    Long,
}

impl Left {
    /// Whether something is missing that a writer would look for.
    pub(crate) fn short(self) -> bool {
        !matches!(self, Self::Link | Self::Module)
    }
}

impl From<disk::Error> for Note {
    fn from(error: disk::Error) -> Self {
        Self::Refused(error.into())
    }
}

#[cfg(test)]
mod tests {
    use super::Left;

    #[test]
    fn a_file_that_is_missing_is_missed_and_a_link_is_not() {
        for why in [Left::Big { limit: 1 }, Left::Lfs, Left::Name, Left::Long] {
            assert!(why.short(), "{why}");
        }
        assert!(!Left::Link.short() && !Left::Module.short());
    }
}
