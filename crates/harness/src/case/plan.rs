use std::num::NonZeroU32;
use std::num::NonZeroUsize;
use std::str::FromStr;

use jiff::Timestamp;
use model::Secret;
use site::{Host, Limits, Shrink};
use strum::VariantNames;

/// A key of a case's `@host` section.
#[derive(Debug, Clone, Copy, strum::EnumString, strum::VariantNames)]
#[strum(serialize_all = "snake_case")]
enum Key {
    Address,
    Given,
    Ink,
    Secret,
    Name,
    Now,
    Files,
    FileBytes,
    TotalBytes,
    Folders,
    Depth,
    Front,
    Code,
    Math,
    Text,
    Notes,
    List,
    Output,
    Widths,
    Pixels,
    Memory,
    Later,
    Cards,
    Search,
    SearchBytes,
}

/// The host a case is built for. Defaults are small and fast; a case changes what it is about.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Where the site lives.
    pub address: String,
    /// The address it keeps for good, when it lives at another.
    pub given: Option<String>,
    /// Where the ink is that publishes it.
    pub ink: Option<String>,
    /// What drafts get their address from, a byte said over and over.
    pub secret: Option<Secret>,
    /// The site's name when `_ink.toml` gives none.
    pub name: String,
    /// The time. By default the last there is, so that a case may use any date.
    pub now: Timestamp,
    /// The folder limits.
    pub limits: Limits,
    /// How pictures are shrunk.
    pub shrink: Shrink,
    /// Whether pages without a picture get a card.
    pub cards: bool,
    /// Whether whoever serves the site answers a search.
    pub search: bool,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            address: "https://wren.uses.ink".to_owned(),
            given: None,
            ink: None,
            secret: None,
            name: "wren".to_owned(),
            now: Timestamp::MAX,
            limits: Limits {
                files: 1000,
                file_bytes: 1 << 20,
                total_bytes: 1 << 26,
                folders: 16,
                depth: 32,
                front: 1 << 14,
                code: 1 << 14,
                math: 1 << 14,
                text: 1 << 20,
                notes: 100,
                list: NonZeroUsize::MAX,
                output: 1 << 28,
                search: 1 << 20,
            },
            shrink: Shrink {
                widths: vec![const { NonZeroU32::new(16).unwrap() }],
                quality: 50.0,
                speed: 10,
                pixels: 1 << 22,
                memory: 1 << 28,
                together: 1 << 28,
                later: false,
            },
            cards: false,
            search: true,
        }
    }
}

impl Plan {
    /// The host this plan describes.
    ///
    /// # Panics
    /// When the address is no site address: the case is wrong, not ink.
    #[must_use]
    pub fn host(&self) -> Host {
        let address = self.address.parse().unwrap_or_else(|e| panic!("case address {}: {e}", self.address));
        let given =
            self.given.as_ref().map(|given| given.parse().unwrap_or_else(|e| panic!("case given {given}: {e}")));
        let ink = self.ink.as_ref().map(|ink| ink.parse().unwrap_or_else(|e| panic!("case ink {ink}: {e}")));
        Host {
            address,
            given,
            name: self.name.clone(),
            ink,
            secret: self.secret,
            now: self.now,
            limits: self.limits,
            cards: self.cards,
            search: self.search,
            shrink: self.shrink.clone(),
        }
    }

    /// Applies one `key = value` line of a case's `@host` section.
    ///
    /// # Panics
    /// On a key the plan does not know or a value of the wrong kind.
    pub fn set(&mut self, key: &str, value: &str) {
        let known = || panic!("@host has no {key}; it has {}", Key::VARIANTS.join(", "));
        match key.parse().unwrap_or_else(|_| known()) {
            Key::Address => value.clone_into(&mut self.address),
            Key::Given => self.given = Some(value.to_owned()),
            Key::Ink => self.ink = Some(value.to_owned()),
            Key::Secret => self.secret = Some(Secret::new([Self::number(key, value); 32])),
            Key::Name => value.clone_into(&mut self.name),
            Key::Now => self.now = value.parse().unwrap_or_else(|e| panic!("@host now {value}: {e}")),
            Key::Files => self.limits.files = Self::number(key, value),
            Key::FileBytes => self.limits.file_bytes = Self::number(key, value),
            Key::TotalBytes => self.limits.total_bytes = Self::number(key, value),
            Key::Folders => self.limits.folders = Self::number(key, value),
            Key::Front => self.limits.front = Self::number(key, value),
            Key::Code => self.limits.code = Self::number(key, value),
            Key::Math => self.limits.math = Self::number(key, value),
            Key::Text => self.limits.text = Self::number(key, value),
            Key::Notes => self.limits.notes = Self::number(key, value),
            Key::List => self.limits.list = Self::number(key, value),
            Key::Output => self.limits.output = Self::number(key, value),
            Key::Depth => self.limits.depth = Self::number(key, value),
            Key::Widths => self.shrink.widths = value.split(',').map(|w| Self::number(key, w.trim())).collect(),
            Key::Pixels => self.shrink.pixels = Self::number(key, value),
            Key::Memory => {
                self.shrink.memory = Self::number(key, value);
                self.shrink.together = self.shrink.memory;
            }
            Key::Later => self.shrink.later = Self::number(key, value),
            Key::Cards => self.cards = Self::number(key, value),
            Key::Search => self.search = Self::number(key, value),
            Key::SearchBytes => self.limits.search = Self::number(key, value),
        }
    }

    fn number<N: FromStr>(key: &str, value: &str) -> N {
        value.parse().unwrap_or_else(|_| panic!("@host {key}: {value} is no number it can hold"))
    }
}
