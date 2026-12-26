use std::collections::BTreeMap;
use std::str::FromStr;

use crate::math::Notation;
use crate::{Account, Address, Elsewhere, Gate, Key, Look, Mail, Me, Path, Signup, Zone};

/// A site's resolved settings. Every field is set: defaults and layers were applied before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Where the site lives.
    pub address: Address,
    /// The address the host gave it, which stays whatever domain comes or goes: what has to stay the same for good,
    /// as the ids of a feed, is made from this one.
    pub given: Address,
    /// The site's name in its header and feed.
    pub title: String,
    /// One sentence about the site, for search engines and the feed.
    pub description: Option<String>,
    /// How the site looks.
    pub look: Look,
    /// The language its formulas are typed in.
    pub math: Notation,
    /// The language most of it is written in.
    pub lang: Option<Lang>,
    /// Whether an Atom feed of posts is written.
    pub feed: bool,
    /// Whether it can be searched, where someone is there to answer.
    pub search: bool,
    /// The ink its pages say they are made with, unless its writer or the host would rather not.
    pub credit: Option<Address>,
    /// The writer's name, for the feed and page metadata.
    pub author: Option<String>,
    /// Where the day of a post begins.
    pub timezone: Zone,
    /// Where else the writer is.
    pub me: Vec<Me>,
    /// What takes in the webmentions of its pages.
    pub mentions: Option<Elsewhere>,
    /// Where readers sign up to get its posts by mail.
    pub newsletter: Option<Signup>,
    /// The server its writer sends it to, which no page shows.
    pub server: Option<Gate>,
}

impl Settings {
    /// Where readers reply to: the first mail address in `me`.
    #[must_use]
    pub fn mail(&self) -> Option<&Mail> {
        self.me.iter().find_map(|me| match me {
            Me::Mail(mail) => Some(mail),
            Me::Account(_) | Me::Page(_) => None,
        })
    }

    /// The account a search for the site finds: the first in `me`.
    #[must_use]
    pub fn account(&self) -> Option<&Account> {
        self.me.iter().find_map(|me| match me {
            Me::Account(account) => Some(account),
            Me::Mail(_) | Me::Page(_) => None,
        })
    }

    /// The writer's pages on other sites.
    pub fn pages(&self) -> impl Iterator<Item = &Elsewhere> {
        self.me.iter().filter_map(|me| match me {
            Me::Page(page) => Some(page),
            Me::Mail(_) | Me::Account(_) => None,
        })
    }
}

/// A BCP 47 language tag as written: `en`, `fr-CH`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lang(String);

/// A text that is no language tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a language tag")]
pub struct LangError;

impl FromStr for Lang {
    type Err = LangError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        unspliced::Lang::checked(text).map(|tag| Self(tag.as_str().to_owned())).or(Err(LangError))
    }
}

impl Lang {
    /// The tag as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Lang {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where a setting's value came from, lowest layer first.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// ink's own default.
    Default,
    /// The host running the build (the CLI's flags, the server's account).
    Host,
    /// `_ink.toml` at the root or in a section.
    File(Path),
    /// A file's front matter.
    Front(Path),
}

/// The origin of every resolved key, for `ink explain`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origins(pub BTreeMap<Key, Origin>);

impl Origins {
    /// The value of the last layer that sets `key`, or `default`; records where it came from.
    pub fn pick<T>(
        &mut self,
        key: Key,
        default: (T, Origin),
        layers: impl IntoIterator<Item = (Option<T>, Origin)>,
    ) -> T {
        let (value, origin) =
            layers.into_iter().filter_map(|(value, origin)| value.map(|v| (v, origin))).last().unwrap_or(default);
        self.0.insert(key, origin);
        value
    }
}
