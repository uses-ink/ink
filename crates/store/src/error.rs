use camino::Utf8PathBuf;
use model::{Blame, Coded};

/// A store operation that failed; never a failed build, only a warning and a recompute.
///
/// Each variant names its stable code, documented in `docs/reference/codes.md`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, strum::IntoStaticStr, strum::VariantNames)]
#[non_exhaustive]
pub enum Error {
    /// An object could not be read.
    #[error("could not read {path}")]
    #[strum(serialize = "store.read")]
    Read {
        /// The object.
        path: Utf8PathBuf,
    },
    /// An object is not what was written; it was removed.
    #[error("{path} was damaged, so it is made again")]
    #[strum(serialize = "store.damaged")]
    Damaged {
        /// The object.
        path: Utf8PathBuf,
    },
    /// An object could not be written.
    #[error("could not write {path}")]
    #[strum(serialize = "store.write")]
    Write {
        /// The object.
        path: Utf8PathBuf,
    },
}

impl Coded for Error {
    fn code(&self) -> &'static str {
        self.into()
    }

    fn help(&self) -> String {
        let help = match self {
            Self::Read { .. } | Self::Write { .. } => {
                "check there is space and you may write there; until then ink makes the bytes on every build"
            }
            Self::Damaged { .. } => "nothing to do; if it keeps happening, check the disk",
        };
        help.to_owned()
    }

    fn blame(&self) -> Blame {
        Blame::Machine
    }
}
