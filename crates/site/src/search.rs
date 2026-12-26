mod kept;
mod passage;
mod query;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use jiff::civil::Date;
use model::{Findable, Route, Titled, Wording};

pub use kept::Kept;
pub use passage::Passage;
pub use query::{Level, Query};

use crate::host::Limits;

/// Where a search reads the words of a site. It asks for one text at a time, so that who has them on a disk holds one.
pub trait Library {
    /// Why a text could not be read.
    type Error;

    /// Every page that may be found, in the order their texts are read fastest.
    fn pages(&self) -> impl Iterator<Item = (&Route, &Titled)>;

    /// The words of a page, made plain.
    ///
    /// # Errors
    /// When they cannot be read.
    fn plain(&self, route: &Route) -> Result<Cow<'_, str>, Self::Error>;

    /// The same words as they were typed.
    ///
    /// # Errors
    /// When they cannot be read.
    fn typed(&self, route: &Route) -> Result<Cow<'_, str>, Self::Error>;
}

impl Library for Findable {
    type Error = std::convert::Infallible;

    fn pages(&self) -> impl Iterator<Item = (&Route, &Titled)> {
        self.pages.iter().map(|(route, page)| (route, &page.titled))
    }

    fn plain(&self, route: &Route) -> Result<Cow<'_, str>, Self::Error> {
        Ok(self.text(route, Wording::plain).into())
    }

    fn typed(&self, route: &Route) -> Result<Cow<'_, str>, Self::Error> {
        Ok(self.text(route, Wording::typed).into())
    }
}

/// How good a page is: the least is the best.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Rank<'a> {
    level: Level,
    /// Whether not all of the words are in what stands over its text.
    deep: bool,
    /// The newest first, and those without a day last.
    date: Reverse<Option<Date>>,
    /// By title.
    titled: &'a Titled,
    route: &'a Route,
}

/// A page that has all words of a search.
#[derive(Debug)]
pub struct Hit<'a> {
    /// Where it lives.
    pub route: &'a Route,
    /// What is said of it.
    pub titled: &'a Titled,
    /// Where in its text the words are; `None` when they are all over it.
    pub passage: Option<Passage>,
}

/// What a search found.
#[derive(Debug, Default)]
pub struct Found<'a> {
    /// The best pages, the best first.
    pub hits: Vec<Hit<'a>>,
    /// How many there are.
    pub count: usize,
    /// Whether the words are only inside other words.
    pub inside: bool,
}

impl Query {
    /// The most pages that are shown: as many as a list has on one page.
    const MOST: usize = Limits::HOSTED.list.get();

    /// Finds the pages that have every word. Those with a word that is only inside others count when there are no better.
    ///
    /// # Errors
    /// When the words of a page cannot be read.
    pub fn find<'a, L: Library>(&self, library: &'a L) -> Result<Found<'a>, L::Error> {
        let mut best: BinaryHeap<Rank<'_>> = BinaryHeap::new();
        let (mut near, mut inside) = (0_usize, 0_usize);
        for (route, titled) in library.pages() {
            let plain = library.plain(route)?;
            let Some((level, deep)) = self.rank(&plain) else { continue };
            let count = if level == Level::Inside { &mut inside } else { &mut near };
            *count = count.saturating_add(1);
            best.push(Rank { level, deep, date: Reverse(titled.date), titled, route });
            if best.len() > Self::MOST {
                best.pop();
            }
        }
        let only = near == 0;
        let best = best.into_sorted_vec().into_iter().filter(|rank| only || rank.level != Level::Inside);
        let hits = best.map(|Rank { level, route, titled, .. }| {
            let passage = Passage::of(self, level, &library.plain(route)?, &library.typed(route)?);
            Ok(Hit { route, titled, passage })
        });
        let hits = hits.collect::<Result<_, _>>()?;
        Ok(Found { hits, count: if only { inside } else { near }, inside: only && inside > 0 })
    }

    /// The newest posts, for who found nothing.
    pub fn newest<L: Library>(library: &L, most: usize) -> Vec<Hit<'_>> {
        let mut posts: Vec<_> = library.pages().filter(|(_, titled)| titled.date.is_some()).collect();
        posts.sort_by_key(|(_, titled)| (Reverse(titled.date), &titled.title));
        posts.into_iter().take(most).map(|(route, titled)| Hit { route, titled, passage: None }).collect()
    }
}
