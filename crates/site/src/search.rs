mod kept;
mod passage;
mod query;
#[cfg(test)]
mod tests;
mod words;

use std::borrow::Cow;
use std::collections::BinaryHeap;

use model::{Findable, Plain, Route, Titled, Wording};

pub use kept::{Budget, Kept};
pub use passage::Passage;
pub use query::{Level, Query};

use crate::host::Limits;

/// Where a search reads words: of the pages of a site, or of files. It asks for one text at a time, so that who has them on a disk holds one.
pub trait Library {
    /// What a page is called there.
    type Key;
    /// Why a text could not be read.
    type Error;

    /// Every page that may be found, the [newest first](Titled::age): a search may end before the last.
    fn pages(&self) -> impl Iterator<Item = (&Self::Key, &Titled)>;

    /// The words of a page, made plain.
    ///
    /// # Errors
    /// When they cannot be read.
    fn plain(&self, page: &Self::Key) -> Result<Cow<'_, str>, Self::Error>;

    /// The same words as they were typed.
    ///
    /// # Errors
    /// When they cannot be read.
    fn typed(&self, page: &Self::Key) -> Result<Cow<'_, str>, Self::Error>;
}

impl Library for Findable {
    type Key = Route;
    type Error = std::convert::Infallible;

    fn pages(&self) -> impl Iterator<Item = (&Route, &Titled)> {
        let mut pages: Vec<_> = self.pages.iter().map(|(route, page)| (route, &page.titled)).collect();
        pages.sort_by_key(|(_, titled)| titled.age());
        pages.into_iter()
    }

    fn plain(&self, route: &Route) -> Result<Cow<'_, str>, Self::Error> {
        Ok(self.text(route, Wording::plain).into())
    }

    fn typed(&self, route: &Route) -> Result<Cow<'_, str>, Self::Error> {
        Ok(self.text(route, Wording::typed).into())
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
    /// How many of all pages were looked at, the newest, when that is not all: there was no more time.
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
        let pages: Vec<(&L::Key, &Titled)> = library.pages().collect();
        let mut best: BinaryHeap<Rank> = BinaryHeap::new();
        let (mut near, mut inside, mut part) = (0_usize, 0_usize, None);
        for (place, (page, _)) in pages.iter().enumerate() {
            if place > 0 && !more(Step::Look) {
                part = Some((place, pages.len()));
                break;
            }
            let Some((level, deep)) = words.rank(&library.plain(page)?) else { continue };
            let count = if level == Level::Inside { &mut inside } else { &mut near };
            *count = count.saturating_add(1);
            let bare = match &self.marked {
                Some(marked) => {
                    marked.rank(&Plain::cased(&library.typed(page)?)).is_none_or(|(there, _)| there > level)
                }
                None => false,
            };
            best.push(Rank { level, deep, bare, place });
            if best.len() > Self::MOST {
                best.pop();
            }
        }
        let only = near == 0;
        let best = best.into_sorted_vec().into_iter().filter(|rank| only || rank.level != Level::Inside);
        let hits = best.filter_map(|Rank { level, place, .. }| Some((level, *pages.get(place)?)));
        let hits = hits.map(|(level, (page, titled))| {
            // Without the time for it a page is shown by its title.
            let passage = if more(Step::Show) {
                Passage::of(words, level, &library.plain(page)?, &library.typed(page)?)
            } else {
                None
            };
            Ok(Hit { page, titled, passage })
        });
        let hits = hits.collect::<Result<_, _>>()?;
        Ok(Found { hits, count: if only { inside } else { near }, inside: only && inside > 0, part })
    }

    /// The newest posts, for who found nothing.
    pub fn newest<L: Library>(library: &L, most: usize) -> Vec<Hit<'_, L::Key>> {
        let posts = library.pages().filter(|(_, titled)| titled.date.is_some());
        posts.take(most).map(|(page, titled)| Hit { page, titled, passage: None }).collect()
    }
}
