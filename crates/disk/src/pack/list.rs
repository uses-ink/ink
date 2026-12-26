use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufWriter;

use exn::ResultExt;
use model::{Account, Codec, Hash, Keep, Media, Route, Size};
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use super::head::Head;
use super::{Boot, Pack, Words};
use crate::error::Error;

/// The site in a pack: every file of it, and where in the pack it is.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct List {
    /// How the compressed copies are made.
    #[serde_as(as = "DisplayFromStr")]
    pub squeeze: Hash,
    /// What made the site beside its folder; `None` when that was not said.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub by: Option<Hash>,
    /// When it was written.
    pub boot: Option<Boot>,
    /// Whether all of it was safe on the disk before this was written.
    pub safe: bool,
    /// The files.
    #[serde_as(as = "BTreeMap<DisplayFromStr, _>")]
    pub files: BTreeMap<Route, Item>,
    /// Where what a search reads is; `None` for a site that is not searched.
    pub words: Option<Words>,
    /// What the builder said of the site.
    pub record: Option<Span>,
    /// The account a search for the site's name finds, which changes with the site.
    #[serde_as(as = "Option<DisplayFromStr>")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<Account>,
}

/// One file of a site.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// What kind of file it is.
    #[serde_as(as = "DisplayFromStr")]
    pub media: Media,
    /// How long a browser may keep it.
    #[serde_as(as = "DisplayFromStr")]
    pub keep: Keep,
    /// Whether it is a page to be read.
    pub page: bool,
    /// Whether it is only for who has its address.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shut: bool,
    /// The hash of its bytes, uncompressed.
    #[serde_as(as = "DisplayFromStr")]
    pub hash: Hash,
    /// Its bytes.
    pub whole: Span,
    /// Its compressed copies, as far as they are made.
    #[serde_as(as = "BTreeMap<DisplayFromStr, _>")]
    pub copies: BTreeMap<Codec, Span>,
}

/// A part of a pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "(u64, u64)", into = "(u64, u64)")]
pub struct Span {
    /// Where it starts.
    pub at: u64,
    /// How many bytes it has.
    pub len: u64,
}

impl From<(u64, u64)> for Span {
    fn from((at, len): (u64, u64)) -> Self {
        Self { at, len }
    }
}

impl From<Span> for (u64, u64) {
    fn from(Span { at, len }: Span) -> Self {
        (at, len)
    }
}

impl Span {
    /// Whether it is within so many bytes.
    #[must_use]
    pub fn within(self, bytes: u64) -> bool {
        self.at.checked_add(self.len).is_some_and(|end| end <= bytes)
    }
}

impl List {
    /// That of a pack with no site in it yet.
    pub(super) fn empty(squeeze: Hash, boot: Option<Boot>) -> Self {
        Self { squeeze, by: None, boot, safe: false, files: BTreeMap::new(), words: None, record: None, account: None }
    }

    /// The most bytes it may have, some fifty thousand files: a server holds one for each site it serves, and a build that
    /// was taken over could write any.
    pub const MOST: u64 = 16 << 20;

    /// Whether what it lists is there: it was safe on the disk, or the system runs still that wrote it.
    pub fn holds(&self, boot: Option<&Boot>) -> bool {
        self.safe || (boot.is_some() && self.boot.as_ref() == boot)
    }

    fn spans(&self) -> impl Iterator<Item = &Span> {
        let files = self.files.values().flat_map(|item| std::iter::once(&item.whole).chain(item.copies.values()));
        let words = self.words.iter().flat_map(|words| [&words.masthead, &words.catalog]);
        files.chain(words).chain(&self.record)
    }

    /// Every part of the pack that is of the site, but its [words](Self::words).
    pub fn spans_mut(&mut self) -> impl Iterator<Item = &mut Span> {
        let files = self.files.values_mut();
        let files = files.flat_map(|item| std::iter::once(&mut item.whole).chain(item.copies.values_mut()));
        files.chain(&mut self.record)
    }

    /// How many bytes of the pack are of the site.
    pub fn live(&self) -> u64 {
        let texts = self.words.map_or(0, |words| words.texts);
        self.spans().fold(texts, |sum, span| sum.saturating_add(span.len))
    }

    /// Whether all of it is within a pack of so many bytes.
    pub fn within(&self, bytes: u64) -> bool {
        self.spans().all(|span| span.within(bytes))
    }

    /// Adds it to a pack, and says what the head must be for it to count.
    ///
    /// # Errors
    /// When it is longer than a server reads, or cannot be written.
    pub fn put(&self, out: &mut BufWriter<&File>) -> exn::Result<Head, Error> {
        let failed = || Error::Write { path: Pack::NAME.into() };
        let text = serde_json::to_vec(self).or_raise(failed)?;
        if u64::try_from(text.len()).is_ok_and(|bytes| bytes > Self::MOST) {
            exn::bail!(Error::Crowded { limit: Size(Self::MOST) });
        }
        Ok(Head { list: Pack::add(out, &text).or_raise(failed)?, hash: *Hash::of(&text).as_bytes() })
    }
}
