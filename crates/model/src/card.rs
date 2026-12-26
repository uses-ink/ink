use std::iter;

use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::{Look, steers};

/// What the picture beside a link to a page says, when the page has none of its own.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    /// The page's title, or the first of it when it is longer than any card.
    pub title: String,
    /// The site's name, as much of it.
    pub name: String,
    /// The page's look.
    #[serde_as(as = "DisplayFromStr")]
    pub look: Look,
}

impl Card {
    /// How large it is, in pixels: what those who show links ask for.
    pub const SIZE: (u16, u16) = (1200, 630);
    /// No card has room for more characters than this.
    pub const LONGEST: usize = 400;

    /// The card of a page.
    #[must_use]
    pub fn new(title: &str, name: &str, look: Look) -> Self {
        Self { title: Self::cut(title), name: Self::cut(name), look }
    }

    /// As much as may be shown, on one line.
    fn cut(text: &str) -> String {
        let mut words = text.split_whitespace();
        let first = words.next().into_iter();
        let rest = words.flat_map(|word| iter::once(" ").chain([word]));
        first.chain(rest).flat_map(str::chars).filter(|c| !steers(*c)).take(Self::LONGEST).collect()
    }
}
