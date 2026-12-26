mod shelved;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufWriter;

use exn::ResultExt;
use model::{Findable, Hash, Masthead, Route, Titled, Worded, Wording};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_with::{DisplayFromStr, serde_as};

use super::{List, Pack, Span};
use crate::error::Error;
pub use shelved::Shelved;

/// Where in a pack is what a search reads. The [`List`] of a site says no more of it, so that a site nobody searches takes
/// a server no more memory for it than this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    /// The [`Masthead`].
    pub masthead: Span,
    /// The [`Catalog`].
    pub catalog: Span,
    /// How many bytes the texts have that it lists.
    pub texts: u64,
}

/// The words of a site's pages, and where in the pack they are.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    #[serde_as(as = "BTreeMap<DisplayFromStr, _>")]
    texts: BTreeMap<Route, Text>,
}

/// Those of one page.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    titled: Titled,
    #[serde_as(as = "DisplayFromStr")]
    hash: Hash,
    plain: Span,
    typed: Span,
    /// How much of both is what stands over the text.
    head: Head,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    plain: u64,
    typed: u64,
}

impl Text {
    /// The same without what stands under its head.
    fn cut(&mut self) {
        self.plain.len = self.plain.len.min(self.head.plain);
        self.typed.len = self.typed.len.min(self.head.typed);
    }
}

impl Catalog {
    fn bytes(&self) -> u64 {
        self.texts.values().fold(0, |sum, text| sum.saturating_add(text.plain.len).saturating_add(text.typed.len))
    }

    /// Every text of it: first those a search reads all of, one after the other as it reads them.
    fn spans_mut(&mut self) -> impl Iterator<Item = &mut Span> {
        let mut texts: Vec<_> = self.texts.values_mut().collect();
        texts.sort_by(|one, other| one.titled.age().cmp(&other.titled.age()));
        let (plain, typed): (Vec<_>, Vec<_>) = texts.into_iter().map(|text| (&mut text.plain, &mut text.typed)).unzip();
        plain.into_iter().chain(typed)
    }
}

impl Pack {
    /// Adds what of `findable` is not in the pack yet, and says where all of it is.
    pub(super) fn worded(
        &self,
        findable: Option<&Findable>,
        out: &mut BufWriter<&File>,
    ) -> exn::Result<Option<(Words, Catalog)>, Error> {
        let Some(Findable { masthead, pages }) = findable else { return Ok(None) };
        let failed = || Error::Write { path: self.path() };
        let kept =
            self.catalog.as_ref().filter(|(span, _)| self.list.words.is_some_and(|words| words.catalog == *span));
        let known = match kept {
            Some((_, kept)) => Cow::Borrowed(kept),
            None => Cow::Owned(self.known()?),
        };
        let both = |page: &Worded, read: fn(&Wording) -> &str| {
            [read(&page.head), page.body.as_ref().map_or("", |body| read(body))].concat()
        };
        // Whoever holds on to the last site sees what is the same without a hash of it.
        let last = self.last.as_ref().and_then(|last| last.findable.as_ref());
        let same = |route: &Route, page: &Worded| last.is_some_and(|last| last.pages.get(route) == Some(page));
        let mut catalog = Catalog::default();
        let mut new = Vec::new();
        for (route, page) in pages {
            let there = known.texts.get(route);
            let hash = match there.filter(|_| same(route, page)) {
                Some(text) => text.hash,
                None => Hash::of([both(page, Wording::plain), both(page, Wording::typed)].concat().as_bytes()),
            };
            let there = there.filter(|text| text.hash == hash);
            let (plain, typed) = there.map(|text| (text.plain, text.typed)).unwrap_or_default();
            let head = Head { plain: page.head.plain().len() as u64, typed: page.head.typed().len() as u64 };
            catalog.texts.insert(route.clone(), Text { titled: page.titled.clone(), hash, plain, typed, head });
            if there.is_none() {
                new.push((route, page));
            }
        }
        new.sort_by(|(_, one), (_, other)| one.titled.age().cmp(&other.titled.age()));
        for (route, page) in &new {
            let plain = Self::add(out, both(page, Wording::plain).as_bytes()).or_raise(failed)?;
            catalog.texts.entry((*route).clone()).and_modify(|text| text.plain = plain);
        }
        for (route, page) in new {
            let typed = Self::add(out, both(page, Wording::typed).as_bytes()).or_raise(failed)?;
            catalog.texts.entry(route.clone()).and_modify(|text| text.typed = typed);
        }
        let last = self.list.words.map(|words| self.parsed::<Masthead>(words.masthead)).transpose()?.flatten();
        let masthead = match self.list.words.filter(|_| last.as_ref() == Some(masthead)) {
            Some(words) => words.masthead,
            None => Self::told(out, masthead)?,
        };
        let place = match self.list.words.filter(|_| *known == catalog) {
            Some(words) => words.catalog,
            None => Self::told(out, &catalog)?,
        };
        Ok(Some((Words { masthead, catalog: place, texts: catalog.bytes() }, catalog)))
    }

    /// What the catalog there lists. Another ink may have written it, or a build that was taken over.
    fn known(&self) -> exn::Result<Catalog, Error> {
        let there = self.list.words.map(|words| self.parsed::<Catalog>(words.catalog)).transpose()?.flatten();
        let mut there = there.unwrap_or_default();
        let bytes = self.file.metadata().or_raise(|| Error::Write { path: self.path() })?.len();
        there.texts.retain(|_, text| text.plain.within(bytes) && text.typed.within(bytes));
        Ok(there)
    }

    /// Copies all of it to another pack.
    pub(super) fn copied(&self, words: Words, out: &mut BufWriter<&File>) -> exn::Result<Option<Words>, Error> {
        let failed = || Error::Write { path: self.folder.join(Self::NEXT) };
        let Some(mut catalog) = self.parsed::<Catalog>(words.catalog)? else { return Ok(None) };
        for span in catalog.spans_mut() {
            *span = Self::add(out, &self.read(*span)?).or_raise(failed)?;
        }
        let masthead = Self::add(out, &self.read(words.masthead)?).or_raise(failed)?;
        Ok(Some(Words { masthead, catalog: Self::told(out, &catalog)?, texts: words.texts }))
    }

    /// What is told of there, if this ink can read it.
    fn parsed<T: DeserializeOwned>(&self, span: Span) -> exn::Result<Option<T>, Error> {
        Ok(serde_json::from_slice(&self.read(span)?).ok())
    }

    fn told(out: &mut BufWriter<&File>, what: &impl Serialize) -> exn::Result<Span, Error> {
        let failed = || Error::Write { path: Self::NAME.into() };
        let text = serde_json::to_vec(what).or_raise(failed)?;
        if u64::try_from(text.len()).is_ok_and(|bytes| bytes > List::MOST) {
            exn::bail!(Error::Crowded { limit: model::Size(List::MOST) });
        }
        Self::add(out, &text).or_raise(failed)
    }
}
