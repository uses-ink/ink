use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use exn::ResultExt;
use model::{Masthead, Route, Titled};
use serde::de::DeserializeOwned;
use site::{Budget, Stint};

use super::{Catalog, Text};
use crate::error::Error;
use crate::pack::{List, Published, Span, Stretch};

/// The words of a site that is served, to be searched. Only what the site shows as a page is among them, whatever its
/// catalog says: a build that was taken over could list anything.
#[derive(Debug)]
pub struct Shelved {
    site: Arc<Published>,
    texts: BTreeMap<Route, Text>,
    /// The most bytes it reads of one text.
    most: u64,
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

    /// The words of its pages: what stands over the texts, then the texts, the newest first, until they are `most` bytes. `None` when it is not searched.
    ///
    /// # Errors
    /// When it cannot be read which they are.
    pub fn words(self: &Arc<Self>, most: u64) -> exn::Result<Option<Shelved>, Error> {
        let Some(words) = self.list.words else { return Ok(None) };
        let failed = || self.unread();
        let Catalog { mut texts } = self.parsed(words.catalog)?;
        let bytes = self.pack.metadata().or_raise(failed)?.len();
        texts.retain(|route, text| {
            let shown = self.get(route).is_some_and(|item| item.page);
            shown && text.plain.within(bytes) && text.typed.within(bytes)
        });
        let mut newest: Vec<(&Route, &mut Text)> = texts.iter_mut().collect();
        newest.sort_by(|(_, one), (_, other)| one.titled.age().cmp(&other.titled.age()));
        let mut budget = Budget::new(most);
        let mut none = BTreeSet::new();
        for (route, text) in &newest {
            if !budget.takes(text.plain.len.min(text.head.plain)) {
                none.insert((*route).clone());
            }
        }
        for (_, text) in newest {
            if !budget.takes(text.plain.len.saturating_sub(text.head.plain)) {
                text.cut();
            }
        }
        texts.retain(|route, _| !none.contains(route));
        Ok(Some(Shelved { site: Arc::clone(self), texts, most }))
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
    fn read(&self, route: &Route, place: fn(&Text) -> Span, stint: &Stint<'_>) -> exn::Result<Option<String>, Error> {
        // Made plain a text may be much shorter than it was typed. One that is that long is found, and shown by its title.
        let place = self.texts.get(route).map(place).filter(|place| place.len <= self.most);
        let Some(place) = place else { return Ok(Some(String::new())) };
        let (mut stretch, mut bytes) = (Stretch::new(&self.site.pack, place), Vec::new());
        while stretch.left() > 0 {
            if !stint.goes(Stint::WORK) {
                return Ok(None);
            }
            bytes.extend(stretch.next(Stint::WORK).or_raise(|| self.site.unread())?);
        }
        let text = String::from_utf8(bytes);
        Ok(Some(text.unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())))
    }
}

impl site::Library for Shelved {
    type Key = Route;
    type Error = exn::Exn<Error>;

    fn pages(&self) -> impl Iterator<Item = (&Route, &Titled)> {
        let mut texts: Vec<_> = self.texts.iter().map(|(route, text)| (route, &text.titled)).collect();
        texts.sort_by(|(_, one), (_, other)| one.age().cmp(&other.age()));
        texts.into_iter()
    }

    fn plain(&self, route: &Route, stint: &Stint<'_>) -> exn::Result<Option<Cow<'_, str>>, Error> {
        Ok(self.read(route, |text| text.plain, stint)?.map(Into::into))
    }

    fn typed(&self, route: &Route, stint: &Stint<'_>) -> exn::Result<Option<Cow<'_, str>>, Error> {
        Ok(self.read(route, |text| text.typed, stint)?.map(Into::into))
    }
}
