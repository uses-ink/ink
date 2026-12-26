use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::{Code, Route};

/// How a file compares with the previous build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum Change {
    /// Not there before.
    New,
    /// There before, different now.
    Changed,
    /// The same as before.
    Same,
    /// There before, gone now.
    Removed,
}

/// What a file became.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum Fate {
    /// Published at a route.
    Published(#[serde_as(as = "DisplayFromStr")] Kind, #[serde_as(as = "DisplayFromStr")] Route),
    /// Used without a route of its own (settings, footer, styles).
    Used(#[serde_as(as = "DisplayFromStr")] Kind),
    /// A draft: nothing on the site leads to it. It has an address where the host has a secret to make one from.
    Draft(#[serde_as(as = "Option<DisplayFromStr>")] Option<Route>),
    /// Kept off the site until its day comes.
    Ahead(Date),
    /// Kept off the site: its name, or a folder above it, starts with `_`.
    Private,
    /// A picture or file that only drafts show: it is at an address under one of theirs, or at none where no draft
    /// has one.
    Shut(#[serde_as(as = "DisplayFromStr")] Kind, #[serde_as(as = "Option<DisplayFromStr>")] Option<Route>),
    /// A picture or file that no page shows or links to: it has no address.
    Unlinked,
    /// Not used, with the code that says why.
    Skipped(#[serde_as(as = "DisplayFromStr")] Code),
    /// Hidden on purpose (dotfiles), not worth a warning.
    Hidden,
    /// Sent before, not this time: its pages are gone.
    Removed,
}

/// Why a file that was sent has no address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::Display)]
pub enum Off {
    /// It says so itself.
    #[strum(serialize = "a draft")]
    Draft,
    /// Its day has not come.
    #[strum(serialize = "dated ahead")]
    Ahead,
    /// Its name, or a folder above it, starts with `_`.
    #[strum(serialize = "private, for the _ in its path")]
    Private,
    /// Nothing shows or links to it.
    #[strum(serialize = "not linked from any page")]
    Unlinked,
    /// ink left it out, and noted why on it.
    #[strum(serialize = "skipped")]
    Skipped,
    /// It shapes the site: settings, a footer, styles.
    #[strum(serialize = "part of the site and no page of it")]
    Used,
}

impl Fate {
    /// The kind of file it was used as; `None` when it was not.
    #[must_use]
    pub fn kind(&self) -> Option<Kind> {
        match self {
            Self::Published(kind, _) | Self::Used(kind) | Self::Shut(kind, _) => Some(*kind),
            Self::Draft(_)
            | Self::Ahead(_)
            | Self::Private
            | Self::Unlinked
            | Self::Skipped(_)
            | Self::Hidden
            | Self::Removed => None,
        }
    }

    /// Whether it is a text of the site, on it now or later.
    #[must_use]
    pub fn page(&self) -> bool {
        matches!(self.kind(), Some(Kind::Post | Kind::Page | Kind::Home | Kind::Section))
            || matches!(self, Self::Draft(_) | Self::Ahead(_))
    }

    /// What became of it, in a word: its kind when it is used.
    #[must_use]
    pub fn word(&self) -> String {
        match self {
            Self::Published(kind, _) | Self::Used(kind) | Self::Shut(kind, Some(_)) => kind.to_string(),
            Self::Skipped(_) => "skipped".to_owned(),
            Self::Ahead(_) | Self::Unlinked | Self::Shut(_, None) => self.to_string(),
            Self::Draft(_) | Self::Private | Self::Hidden | Self::Removed => <&str>::from(self).to_owned(),
        }
    }

    /// Why it has no address; `None` when it has one, or was not sent.
    #[must_use]
    pub fn off(&self) -> Option<Off> {
        match self {
            Self::Published(..) | Self::Hidden | Self::Removed => None,
            Self::Used(_) => Some(Off::Used),
            Self::Draft(_) | Self::Shut(..) => Some(Off::Draft),
            Self::Ahead(_) => Some(Off::Ahead),
            Self::Private => Some(Off::Private),
            Self::Unlinked => Some(Off::Unlinked),
            Self::Skipped(_) => Some(Off::Skipped),
        }
    }
}

/// What kind of file it is to ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, strum::Display, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum Kind {
    /// A dated writing.
    Post,
    /// An undated writing.
    Page,
    /// The home page's text.
    Home,
    /// A section's text.
    Section,
    /// A picture.
    Picture,
    /// Something to take home as it is.
    File,
    /// The writer's CSS.
    Style,
    /// The footer.
    Footer,
    /// What the page for lost addresses says.
    #[strum(to_string = "404 page")]
    Lost,
    /// Settings.
    Settings,
}
