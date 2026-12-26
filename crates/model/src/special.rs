use strum::{EnumMessage as _, VariantArray as _};

use crate::{Near, Path};

/// A file whose name means something to ink, in any case. The last name of each is the one ink prefers when a
/// folder has several.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    strum::EnumString,
    strum::EnumMessage,
    strum::Display,
    strum::VariantArray,
)]
#[strum(ascii_case_insensitive)]
pub enum Special {
    /// The home page's text at the root, a section's in a folder.
    #[strum(serialize = "index.md", serialize = "_index.md", serialize = "README.md", to_string = "_readme.md")]
    Readme,
    /// What shows under every page, at the root.
    #[strum(to_string = "_footer.md")]
    Footer,
    /// What the page for addresses that lead nowhere says, at the root.
    #[strum(to_string = "_404.md")]
    Lost,
    /// The writer's CSS, at the root.
    #[strum(to_string = "_styles.css")]
    Style,
    /// Settings, at the root or in a section.
    #[strum(to_string = "_ink.toml")]
    Settings,
}

/// How far a name is from the one ink prefers: its place among the names that mean the same, and whether its case is
/// another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rank(usize, bool);

impl Special {
    /// Where it is for the whole site, by the name ink prefers.
    #[must_use]
    pub fn path(self) -> Path {
        Path::made(format_args!("{self}"))
    }

    /// The special file at a path, if it is one there.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        let special = path.name().parse::<Self>().ok()?;
        let anywhere = matches!(special, Self::Readme | Self::Settings);
        (anywhere || path.depth() == 0).then_some(special)
    }

    /// The special file that one at the top of the folder is a slip of the keyboard away from, and which of its names.
    #[must_use]
    pub fn meant(path: &Path) -> Option<(Self, &'static str)> {
        if path.depth() != 0 || Self::of(path).is_some() {
            return None;
        }
        // The `_` of ink's own names is what is left out before anything is mistyped; the name as typed goes first.
        let marked = format!("_{}", path.name());
        let far = |name| {
            let typed = Near::far(path.name(), name).map(|far| (far, false));
            typed.into_iter().chain(Near::far(&marked, name).map(|far| (far, true))).min()
        };
        let names = Self::VARIANTS
            .iter()
            .flat_map(|special| special.get_serializations().iter().map(move |name| (far(name), *special, *name)));
        let near =
            names.filter_map(|(far, special, name)| Some((far.filter(|(far, _)| *far <= Near::SLIP)?, special, name)));
        near.min().map(|(_, special, name)| (special, name))
    }

    /// The special file that the one at `path` is named as, in a folder where it means nothing.
    #[must_use]
    pub fn astray(path: &Path) -> Option<Self> {
        let special = path.name().parse::<Self>().ok()?;
        let public = path.parent().is_some_and(|folder| !folder.is_private());
        (public && Self::of(path).is_none()).then_some(special)
    }

    /// Whether the file at a path sets the whole site.
    #[must_use]
    pub fn rules(path: &Path) -> bool {
        path.depth() == 0 && Self::of(path) == Some(Self::Settings)
    }

    /// How far the name of `path` is from the one ink prefers: the file with the least is used.
    #[must_use]
    pub fn rank(self, path: &Path) -> Rank {
        let mut names = self.get_serializations().iter().rev().enumerate();
        let found = names.find(|(_, name)| path.name().eq_ignore_ascii_case(name));
        found.map_or(Rank(usize::MAX, true), |(at, name)| Rank(at, path.name() != *name))
    }
}
