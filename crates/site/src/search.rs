mod kept;
mod passage;
mod query;
mod stint;
#[cfg(test)]
mod tests;
mod words;

use std::borrow::Cow;
use std::collections::BinaryHeap;

use model::{Findable, Plain, Route, Titled, Wording};

pub use kept::{Budget, Kept};
pub use passage::Passage;
pub use query::{Level, Query};
pub use stint::Stint;

use crate::host::Limits;
use words::Words;

/// Where a search reads words: of the pages of a site, or of files. It asks for one text at a time, so that who has them on a disk holds one.
pub trait Library {
    /// What a page is called there.
    type Key;
    /// Why a text could not be read.
    type Error;

    /// Every page that may be found, the [newest first](Titled::age): a search may end before the last.
    fn pages(&self) -> impl Iterator<Item = (&Self::Key, &Titled)>;

    /// The words of a page, made plain; `None` when the time ends before they are read.
    ///
    /// # Errors
    /// When they cannot be read.
    fn plain(&self, page: &Self::Key, stint: &Stint<'_>) -> Result<Option<Cow<'_, str>>, Self::Error>;

    /// The same words as they were typed.
    ///
    /// # Errors
    /// When they cannot be read.
    fn typed(&self, page: &Self::Key, stint: &Stint<'_>) -> Result<Option<Cow<'_, str>>, Self::Error>;
}

impl Library for Findable {
    type Key = Route;
    type Error = std::convert::Infallible;

    fn pages(&self) -> impl Iterator<Item = (&Route, &Titled)> {
        let mut pages: Vec<_> = self.pages.iter().map(|(route, page)| (route, &page.titled)).collect();
        pages.sort_by_key(|(_, titled)| titled.age());
        pages.into_iter()
    }

    fn plain(&self, route: &Route, _: &Stint<'_>) -> Result<Option<Cow<'_, str>>, Self::Error> {
        Ok(Some(self.text(route, Wording::plain).into()))
    }

    fn typed(&self, route: &Route, _: &Stint<'_>) -> Result<Option<Cow<'_, str>>, Self::Error> {
        Ok(Some(self.text(route, Wording::typed).into()))
    }
}

/// What a search is at, for who gives it only so much time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    /// It looks through the pages.
    Look,
    /// It reads where in the best ones the words are.
    Show,
}

/// How good a page is: the least is the best.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    level: Level,
    /// Whether not all of the words are in what stands over its text.
    deep: bool,
    /// Whether it lacks the marks the words were typed with.
    bare: bool,
    /// How many pages are newer.
    place: usize,
}

/// A page that has all words of a search.
#[derive(Debug)]
pub struct Hit<'a, K = Route> {
    /// What it is called.
    pub page: &'a K,
    /// What is said of it.
    pub titled: &'a Titled,
    /// Where in its text the words are; `None` when they are all over it.
    pub passage: Option<Passage>,
}

/// What a search found.
#[derive(Debug)]
pub struct Found<'a, K = Route> {
    /// The best pages, the best first.
    pub hits: Vec<Hit<'a, K>>,
    /// How many there are.
    pub count: usize,
    /// Whether the words are only inside other words.
    pub inside: bool,
    /// How many of all pages were looked at, the newest, when that is not all: there was no more time. One that was not
    /// read to its end is among them if it was found.
    pub part: Option<(usize, usize)>,
}

impl<K> Default for Found<'_, K> {
    fn default() -> Self {
        Self { hits: Vec::new(), count: 0, inside: false, part: None }
    }
}

impl Query {
    /// The most pages that are shown: as many as a list has on one page.
    const MOST: usize = Limits::HOSTED.list.get();

    /// Finds the pages that have every word, as long as there is `more` time for it. Those with a word that is only inside others
    /// count when there are no better.
    ///
    /// # Errors
    /// When the words of a page cannot be read.
    pub fn find<'a, L: Library>(
        &self,
        library: &'a L,
        more: impl Fn(Step) -> bool,
    ) -> Result<Found<'a, L::Key>, L::Error> {
        let Some(words) = &self.plain else { return Ok(Found::default()) };
        let (look, show) = (|| more(Step::Look), || more(Step::Show));
        let (look, show) = (Stint::new(&look), Stint::new(&show));
        let pages: Vec<(&L::Key, &Titled)> = library.pages().collect();
        let mut best: BinaryHeap<Rank> = BinaryHeap::new();
        let (mut near, mut inside, mut part) = (0_usize, 0_usize, None);
        for (place, (page, _)) in pages.iter().enumerate() {
            let rank = if place == 0 || look.ask() { self.rank(words, library, (place, page), &look)? } else { None };
            let looked = place + usize::from(rank.is_some());
            if let Some(rank) = rank {
                let count = if rank.level == Level::Inside { &mut inside } else { &mut near };
                *count = count.saturating_add(1);
                best.push(rank);
                if best.len() > Self::MOST {
                    best.pop();
                }
            }
            if look.over() {
                part = (looked < pages.len()).then_some((looked, pages.len()));
                break;
            }
        }
        let only = near == 0;
        let best = best.into_sorted_vec().into_iter().filter(|rank| only || rank.level != Level::Inside);
        let hits = best.filter_map(|Rank { level, place, .. }| Some((level, *pages.get(place)?)));
        let hits = hits.map(|(level, (page, titled))| {
            // Without the time for it a page is shown by its title.
            let passage = if show.ask() { Self::passage(words, level, library, page, &show)? } else { None };
            Ok(Hit { page, titled, passage })
        });
        let hits = hits.collect::<Result<_, _>>()?;
        Ok(Found { hits, count: if only { inside } else { near }, inside: only && inside > 0, part })
    }

    /// How good the page at a place is; `None` when it lacks a word, or the time ended before it was found there.
    fn rank<L: Library>(
        &self,
        words: &Words,
        library: &L,
        (place, page): (usize, &L::Key),
        stint: &Stint<'_>,
    ) -> Result<Option<Rank>, L::Error> {
        let Some(plain) = library.plain(page, stint)? else { return Ok(None) };
        let Some((level, deep)) = words.rank(&plain, stint) else { return Ok(None) };
        let bare = match &self.marked {
            Some(marked) => {
                let cased = library.typed(page, stint)?.and_then(|typed| stint.made(&typed, Plain::cased));
                cased.and_then(|cased| marked.rank(&cased, stint)).is_none_or(|(there, _)| there > level)
            }
            None => false,
        };
        Ok(Some(Rank { level, deep, bare, place }))
    }

    fn passage<L: Library>(
        words: &Words,
        level: Level,
        library: &L,
        page: &L::Key,
        stint: &Stint<'_>,
    ) -> Result<Option<Passage>, L::Error> {
        let Some((plain, typed)) = library.plain(page, stint)?.zip(library.typed(page, stint)?) else {
            return Ok(None);
        };
        Ok(Passage::of(words, level, &plain, &typed, stint))
    }

    /// The newest posts, for who found nothing.
    pub fn newest<L: Library>(library: &L, most: usize) -> Vec<Hit<'_, L::Key>> {
        let posts = library.pages().filter(|(_, titled)| titled.date.is_some());
        posts.take(most).map(|(page, titled)| Hit { page, titled, passage: None }).collect()
    }
}
