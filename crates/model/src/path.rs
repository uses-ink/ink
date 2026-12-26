use std::borrow::{Borrow, Cow};
use std::fmt;
use std::str::FromStr;

use camino::Utf8Path;
use percent_encoding::percent_decode_str;

use crate::Slug;
use crate::compose::composed;
use crate::visible::steers;

#[cfg(test)]
mod tests;

/// A relative, normalised UTF-8 path inside a folder: `notes/2026-12-18-gears.md`. Accents are composed (NFC), so
/// a name macOS decomposed is the name typed in a link.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Path(String);

/// Where a link leads in a folder.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// The folder itself.
    Root,
    /// Something in it.
    At(Path),
}

/// Why a text is not a [`Path`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathError {
    /// Nothing at all.
    #[error("the path is empty")]
    Empty,
    /// Starts at the root instead of inside the folder.
    #[error("the path starts with /")]
    Absolute,
    /// Holds an empty, `.` or `..` part.
    #[error("the path has an empty, . or .. part")]
    Part,
    /// Holds a backslash, a control character, or one that turns the direction of text.
    #[error("the path holds a backslash or a control character")]
    Character,
}

impl FromStr for Path {
    type Err = PathError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() {
            return Err(PathError::Empty);
        }
        if text.starts_with('/') {
            return Err(PathError::Absolute);
        }
        if text.chars().any(|c| c == '\\' || steers(c)) {
            return Err(PathError::Character);
        }
        if text.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
            return Err(PathError::Part);
        }
        Ok(Self(composed(text).into_owned()))
    }
}

impl Path {
    /// A path ink writes itself, out of parts that are names already.
    pub(crate) fn made(text: fmt::Arguments<'_>) -> Self {
        Self(text.to_string())
    }

    /// What a path of a URL says. A slash that is escaped there is part of a name, and no name here holds one.
    pub(crate) fn unescaped(path: &str) -> Option<Cow<'_, str>> {
        let plain = percent_decode_str(path).decode_utf8().ok()?;
        let parts = |text: &str| text.split('/').count();
        (parts(&plain) == parts(path)).then_some(plain)
    }

    /// The path of these slugs, one in the other; `None` when there are none.
    #[must_use]
    pub fn of<'a>(slugs: impl IntoIterator<Item = &'a Slug>) -> Option<Self> {
        let parts: Vec<&str> = slugs.into_iter().map(Slug::as_str).collect();
        (!parts.is_empty()).then(|| Self(parts.join("/")))
    }

    /// The rest of it inside `folder`; `None` when it is not in there.
    #[must_use]
    pub fn below(&self, folder: &str) -> Option<Self> {
        let rest = self.0.strip_prefix(folder)?.strip_prefix('/')?;
        (!rest.is_empty()).then(|| Self(rest.to_owned()))
    }

    /// The path as written, with `/` between parts.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Its parts, outermost first.
    pub fn parts(&self) -> impl Iterator<Item = &str> {
        self.0.split('/')
    }

    /// The last part: `2026-12-18-gears.md`.
    #[must_use]
    pub fn name(&self) -> &str {
        self.camino().file_name().unwrap_or(&self.0)
    }

    /// The last part without its extension: `2026-12-18-gears`.
    #[must_use]
    pub fn stem(&self) -> &str {
        self.camino().file_stem().unwrap_or(&self.0)
    }

    /// The extension, lowercased: `md`.
    #[must_use]
    pub fn extension(&self) -> Option<String> {
        self.camino().extension().map(str::to_ascii_lowercase)
    }

    /// The folder holding it, if it is not at the root.
    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        self.camino()
            .parent()
            .filter(|parent| !parent.as_str().is_empty())
            .map(|parent| Self(parent.as_str().to_owned()))
    }

    fn camino(&self) -> &Utf8Path {
        Utf8Path::new(&self.0)
    }

    /// The path of a file called `name` next to this one; `None` when that is no name.
    #[must_use]
    pub fn sibling(&self, name: &str) -> Option<Self> {
        self.parent().map_or(Place::Root, Place::At).inside(name).ok()
    }

    /// Whether any part starts with a dot (`.git/`, `.DS_Store`).
    #[must_use]
    pub fn is_hidden(&self) -> bool {
        self.parts().any(|part| part.starts_with('.'))
    }

    /// Whether any part starts with `_` (`_drafts/`, `_later.jpg`), which keeps it off the site.
    #[must_use]
    pub fn is_private(&self) -> bool {
        self.parts().any(|part| part.starts_with('_'))
    }

    /// Whether `other` is somewhere inside it, were it a folder.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        other.0.strip_prefix(&self.0).is_some_and(|rest| rest.starts_with('/'))
    }

    /// How many folders deep it sits: 0 at the root.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.parts().count().saturating_sub(1)
    }
}

impl Place {
    /// Reads a path as a shell types it, from the top of the folder: `/`, `notes/`, `./a.md`, `/notes/../a.md`.
    /// Nothing is above the top: from there `..` leads to the top itself, as `/..` does on any system.
    ///
    /// # Errors
    /// When a part holds what no [`Path`] may.
    pub fn typed(text: &str) -> Result<Self, PathError> {
        let mut parts = Vec::new();
        for part in text.split('/') {
            match part {
                "" | "." => {}
                ".." => drop(parts.pop()),
                part => parts.push(part),
            }
        }
        if parts.is_empty() { Ok(Self::Root) } else { parts.join("/").parse().map(Self::At) }
    }

    /// Reads a path as the shell at the other end of `ssh` would, where `~` is the writer's own folder: the top.
    ///
    /// # Errors
    /// When a part holds what no [`Path`] may.
    pub fn shell(text: &str) -> Result<Self, PathError> {
        let home = text.strip_prefix('~').filter(|rest| rest.is_empty() || rest.starts_with('/'));
        Self::typed(home.unwrap_or(text))
    }

    /// The path that `path` has seen from the top, when it is seen from this folder now.
    #[must_use]
    pub fn under(&self, path: &Path) -> Path {
        match self {
            Self::Root => path.clone(),
            Self::At(folder) => Path(format!("{folder}/{path}")),
        }
    }

    /// The path of what is called `name` in this folder.
    ///
    /// # Errors
    /// When that is no name.
    pub fn inside(&self, name: &str) -> Result<Path, PathError> {
        let name: Path = name.parse()?;
        if name.depth() > 0 {
            return Err(PathError::Part);
        }
        Ok(self.under(&name))
    }
}

/// A path is found by its text.
impl Borrow<str> for Path {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
