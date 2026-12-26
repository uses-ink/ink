use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufWriter;
use std::sync::Arc;

use exn::ResultExt;
use model::{Findable, Hash, Masthead, Route, Titled, Worded, Wording};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_with::{DisplayFromStr, serde_as};

use super::{List, Pack, Published, Span, Stretch};
use crate::error::Error;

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
}

impl Catalog {
    fn bytes(&self) -> u64 {
        self.texts.values().fold(0, |sum, text| sum.saturating_add(text.plain.len).saturating_add(text.typed.len))
    }

    /// Every text of it: first those a search reads all of, one after the other.
    fn spans_mut(&mut self) -> impl Iterator<Item = &mut Span> {
        let (plain, typed): (Vec<_>, Vec<_>) =
            self.texts.values_mut().map(|text| (&mut text.plain, &mut text.typed)).unzip();
        plain.into_iter().chain(typed)
    }
}

impl Pack {
    /// Adds what of `findable` is not in the pack yet, and says where all of it is.
    pub(super) fn worded(
        &self,
        findable: Option<&Findable>,
        out: &mut BufWriter<&File>,
    ) -> exn::Result<Option<Words>, Error> {
        let Some(Findable { masthead, pages }) = findable else { return Ok(None) };
        let failed = || Error::Write { path: self.path() };
        let known = self.list.words.map(|words| self.parsed::<Catalog>(words.catalog)).transpose()?.flatten();
        let mut known = known.unwrap_or_default();
        // Another ink may have written it, or a build that was taken over.
        let bytes = self.file.metadata().or_raise(failed)?.len();
        known.texts.retain(|_, text| text.plain.within(bytes) && text.typed.within(bytes));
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
            catalog.texts.insert(route.clone(), Text { titled: page.titled.clone(), hash, plain, typed });
            if there.is_none() {
                new.push((route, page));
            }
        }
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
        let place = match self.list.words.filter(|_| known == catalog) {
            Some(words) => words.catalog,
            None => Self::told(out, &catalog)?,
        };
        Ok(Some(Words { masthead, catalog: place, texts: catalog.bytes() }))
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

/// The words of a site that is served, to be searched. Only what the site shows as a page is among them, whatever its
/// catalog says: a build that was taken over could list anything.
#[derive(Debug)]
pub struct Shelved {
    site: Arc<Published>,
    texts: BTreeMap<Route, Text>,
}

impl Published {
    /// Whether it can be searched.
    #[must_use]
    pub fn searched(&self) -> bool {
        self.list.words.is_some()
    }

    /// What is around the page it is searched on; `None` when it is not searched.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn masthead(&self) -> exn::Result<Option<Masthead>, Error> {
        self.list.words.map(|words| self.parsed(words.masthead)).transpose()
    }

    /// The words of its pages, as far as they are `most` bytes; `None` when it is not searched.
    ///
    /// # Errors
    /// When it cannot be read which they are.
    pub fn words(self: &Arc<Self>, most: u64) -> exn::Result<Option<Shelved>, Error> {
        let Some(words) = self.list.words else { return Ok(None) };
        let failed = || self.unread();
        let Catalog { mut texts } = self.parsed(words.catalog)?;
        let bytes = self.pack.metadata().or_raise(failed)?.len();
        let mut left = most;
        texts.retain(|route, Text { plain, typed, .. }| {
            let shown = self.get(route).is_some_and(|item| item.page);
            // Made plain, a text is about as long as it was typed.
            let there = plain.within(bytes) && typed.within(bytes) && typed.len <= most;
            let fits = (shown && there).then(|| left.checked_sub(plain.len)).flatten();
            left = fits.unwrap_or(left);
            fits.is_some()
        });
        Ok(Some(Shelved { site: Arc::clone(self), texts }))
    }

    fn parsed<T: DeserializeOwned>(&self, span: Span) -> exn::Result<T, Error> {
        let failed = || self.unread();
        if span.len > List::MOST {
            exn::bail!(failed());
        }
        serde_json::from_slice(&Stretch::new(&self.pack, span).next(usize::MAX).or_raise(failed)?).or_raise(failed)
    }
}

impl Shelved {
    fn read(&self, route: &Route, place: fn(&Text) -> Span) -> exn::Result<String, Error> {
        let Some(text) = self.texts.get(route) else { return Ok(String::new()) };
        let bytes = Stretch::new(&self.site.pack, place(text)).next(usize::MAX).or_raise(|| self.site.unread())?;
        Ok(String::from_utf8(bytes).unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned()))
    }
}

impl site::Library for Shelved {
    type Error = exn::Exn<Error>;

    /// In the order they are in the pack.
    fn pages(&self) -> impl Iterator<Item = (&Route, &Titled)> {
        let mut texts: Vec<_> = self.texts.iter().collect();
        texts.sort_by_key(|(_, text)| text.plain.at);
        texts.into_iter().map(|(route, text)| (route, &text.titled))
    }

    fn plain(&self, route: &Route) -> exn::Result<std::borrow::Cow<'_, str>, Error> {
        self.read(route, |text| text.plain).map(Into::into)
    }

    fn typed(&self, route: &Route) -> exn::Result<std::borrow::Cow<'_, str>, Error> {
        self.read(route, |text| text.typed).map(Into::into)
    }
}
