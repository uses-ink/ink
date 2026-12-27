use std::fmt;

use crate::{Path, Visible};

/// The name of something a host found in a folder.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Name {
    /// A file ink could address.
    Path(Path),
    /// Anything else, made fit to show: a folder not walked into, a name that is no path.
    Other(String),
}

impl Name {
    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Path(path) => path.as_str(),
            Self::Other(name) => name,
        }
    }
}

impl From<&Path> for Name {
    fn from(path: &Path) -> Self {
        Self::Path(path.clone())
    }
}

impl From<Path> for Name {
    fn from(path: Path) -> Self {
        Self::Path(path)
    }
}

impl From<&str> for Name {
    fn from(name: &str) -> Self {
        name.parse().map_or_else(|_| Self::Other(Visible::line(name)), Self::Path)
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}
