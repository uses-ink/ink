use camino::Utf8PathBuf;
use exn::ResultExt;
use model::Hash;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::error::Error;

/// What sites are made by, beside what is in their folders, and each keeps with it: the program, and what it is told, such as the domain. Another
/// of either makes other pages of the same folder.
#[serde_as]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Made(#[serde_as(as = "DisplayFromStr")] pub(super) Hash);

/// A program, told apart from any other version of it.
#[derive(Debug, Clone)]
pub struct Program {
    /// Where it is.
    pub path: Utf8PathBuf,
    /// All of it.
    pub hash: Hash,
}

impl Program {
    /// The one at `path`.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn read(path: Utf8PathBuf) -> exn::Result<Self, Error> {
        let bytes = std::fs::read(&path).or_raise(|| Error::Worker { program: path.clone() })?;
        Ok(Self { hash: Hash::of(&bytes), path })
    }
}

impl Made {
    /// By this program, which is `told` so much.
    #[must_use]
    pub fn by(program: &Program, told: &impl std::hash::Hash) -> Self {
        Self(Hash::digest(&(program.hash, told)))
    }
}

#[cfg(test)]
mod tests {
    use camino::Utf8PathBuf;

    use super::{Made, Program};

    #[test]
    fn another_program_or_domain_makes_other_sites() {
        let temp = tempfile::tempdir().unwrap();
        let path = Utf8PathBuf::from_path_buf(temp.path().join("program")).unwrap();
        let by = |text: &str, told: (&str, bool)| {
            std::fs::write(&path, text).unwrap();
            Made::by(&Program::read(path.clone()).unwrap(), &told)
        };
        let (one, two) = ("https://one.test", "https://two.test");
        let first = by("a", (one, false));
        assert_eq!(by("a", (one, false)), first);
        for other in [by("b", (one, false)), by("a", (two, false)), by("a", (one, true))] {
            assert_ne!(other, first);
        }
    }
}
