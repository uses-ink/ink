use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::Arc;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::{Address, Lang, Look, Plain, Route};

/// Some words of a page as they were typed, and the same made [plain](Plain), line for line. A line is never longer than
/// what stands on the page in one block, with nothing of ink's in between.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Wording {
    typed: String,
    plain: String,
}

impl Wording {
    /// The line that stands before the words of pictures, which no page shows as text.
    pub const PICTURES: &str = "\u{c}";

    /// How the text is typed.
    #[must_use]
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// The same made plain.
    #[must_use]
    pub fn plain(&self) -> &str {
        &self.plain
    }
}

impl From<String> for Wording {
    fn from(typed: String) -> Self {
        Self { plain: Plain::of(&typed), typed }
    }
}

/// What is said of a page that was found, beside its words.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Titled {
    /// Its title.
    pub title: String,
    /// The day of a post.
    pub date: Option<Date>,
    /// The language it is written in.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub lang: Option<Lang>,
}

impl Titled {
    /// What pages are put in order by: the newest first, those without a day last, and those of one day by title.
    #[must_use]
    pub fn age(&self) -> impl Ord + use<'_> {
        (Reverse(self.date), &self.title)
    }
}

/// A page a search can find.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worded {
    /// What is said of it.
    pub titled: Titled,
    /// What it says over its text, in [`Worded::HEAD`] lines: its title, then its day and its tags.
    pub head: Wording,
    /// Its text; `None` when a search of the site reads no more.
    pub body: Option<Arc<Wording>>,
}

impl Worded {
    /// The lines of the head.
    pub const HEAD: usize = 2;
}

/// What is around the page a site is searched on: what [`Site`](crate::Site) has of it, for who has only this.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Masthead {
    /// Where the site lives.
    #[serde_as(as = "DisplayFromStr")]
    pub address: Address,
    /// The site's name.
    pub title: String,
    /// How it looks.
    #[serde_as(as = "DisplayFromStr")]
    pub look: Look,
    /// The language most of it is written in.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub lang: Option<Lang>,
    /// The ink its pages say they are made with.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub credit: Option<Address>,
    /// Whether it has a feed.
    pub feed: bool,
    /// The writer's own icon.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub icon: Option<Route>,
    /// Pages and sections linked in the header, in order.
    #[serde_as(as = "Vec<(_, DisplayFromStr)>")]
    pub menu: Vec<(String, Route)>,
}

impl Findable {
    /// All the words of the page at a route, as they are typed or plain; nothing when there is no such page.
    #[must_use]
    pub fn text(&self, route: &Route, read: fn(&Wording) -> &str) -> String {
        let page = self.pages.get(route);
        page.map(|page| [read(&page.head), page.body.as_ref().map_or("", |body| read(body))].concat())
            .unwrap_or_default()
    }
}

/// All a search of a site needs: the words of its pages, and what is around the page it answers on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Findable {
    /// What is around the page.
    pub masthead: Masthead,
    /// The pages, by route.
    pub pages: BTreeMap<Route, Worded>,
}
