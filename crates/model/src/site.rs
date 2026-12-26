mod list;
mod mailed;
mod tag;

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::Arc;

use jiff::civil::Date;

pub use list::{Leaf, List};
pub use mailed::Mailed;
pub use tag::{Tag, TagId};

use crate::{Lang, Look, Media, Path, Prose, Route, Settings, Tint};

/// A whole site, assembled: every route decided, every link resolved. Emitters read it and nothing changes it.
#[derive(Debug, Clone)]
pub struct Site {
    /// Settings at the root.
    pub settings: Settings,
    /// The home page.
    pub home: Home,
    /// Every post and page.
    pub writings: Vec<Writing>,
    /// The drafts that have an address: nothing on the site leads to them.
    pub drafts: Vec<Writing>,
    /// Every section, outermost first.
    pub sections: Vec<Section>,
    /// Every tag, by name.
    pub tags: Vec<Tag>,
    /// Series of more than one part, by name.
    pub series: Vec<Series>,
    /// Where the tags are listed, when they are.
    pub index: Option<Route>,
    /// Every picture, by where it is served.
    pub pictures: BTreeMap<Route, Picture>,
    /// How wide a picture is at most where no sheet of a page sizes it, as in a feed: the narrowest width the host makes
    /// copies in.
    pub narrowest: Option<NonZeroU32>,
    /// The cards of pages that have no picture, by where the page lives.
    pub cards: BTreeMap<Route, Preview>,
    /// Every file served as it was sent.
    pub files: Vec<File>,
    /// Whether it has a feed: feeds are on and there is a post to put in one.
    pub feed: bool,
    /// The writer's own CSS, loaded after the look.
    pub style: Option<Arc<str>>,
    /// What shows under every page.
    pub footer: Option<Arc<Prose>>,
    /// What the writer has the page for lost addresses say.
    pub lost: Option<Lost>,
    /// Old routes that point at new ones (front matter `aliases`).
    pub aliases: Vec<(Route, Route)>,
}

/// The index of a [`Writing`] in [`Site::writings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WritingId(pub usize);

/// The index of a [`Section`] in [`Site::sections`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SectionId(pub usize);

/// The home page: what the readme says, then the posts at the root, newest first.
#[derive(Debug, Clone)]
pub struct Home {
    /// The readme's title, when the site is named something else.
    pub title: Option<String>,
    /// One sentence about it, over the site's own.
    pub description: Option<String>,
    /// The picture its writer chose to show beside a link to it.
    pub image: Option<Route>,
    /// Its look.
    pub look: Look,
    /// The readme's text.
    pub intro: Option<Arc<Prose>>,
    /// Posts at the root, newest first.
    pub posts: List,
    /// Pages and sections linked in the header of every page, in order.
    pub menu: Vec<(String, Route)>,
    /// The same, on the home page itself: when they are too many for a header, and `menu` is empty, or when that page
    /// would have nothing else on it.
    pub list: Vec<Listed>,
}

/// A page or section on the home page.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Listed {
    /// Its title.
    pub title: String,
    /// Where it lives.
    pub route: Route,
    /// One sentence about it.
    pub description: Option<String>,
    /// The language it is written in.
    pub lang: Option<Lang>,
}

impl Site {
    /// The names of the writer's own icon, of which the first there is, is used.
    const ICONS: [&'static str; 2] = ["favicon.svg", "favicon.png"];

    /// The posts, newest first, those of one day by title.
    #[must_use]
    pub fn newest(&self) -> Vec<(Date, &Writing)> {
        let mut posts: Vec<(Date, &Writing)> = self.writings.iter().filter_map(|w| Some((w.date()?, w))).collect();
        posts.sort_by_key(|(date, post)| (Reverse(*date), &post.title));
        posts
    }

    /// The picture a browser shows in the tab of a page, when the writer sent one by that name.
    #[must_use]
    pub fn icon(&self) -> Option<&Picture> {
        Self::ICONS.iter().find_map(|name| self.pictures.get(&Route::file(name)))
    }

    /// The icon a phone puts on its home screen, which takes no drawing: the writer's own, when they sent a PNG.
    #[must_use]
    pub fn touch(&self) -> Option<&Picture> {
        Self::ICONS
            .iter()
            .filter_map(|name| self.pictures.get(&Route::file(name)))
            .find(|icon| icon.media == Media::Png)
    }

    /// The picture to show beside a link to a page: the one its writer chose, or the first in its text.
    #[must_use]
    pub fn preview(&self, image: Option<&Route>, doc: Option<&Prose>) -> Option<&Picture> {
        let mut within = doc.into_iter().flat_map(Prose::pictures).filter_map(|route| self.pictures.get(route));
        let chosen = image.and_then(|route| self.pictures.get(route));
        chosen.or_else(|| within.find(|picture| picture.media.previews()))
    }
}

/// The picture of a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// Where it is served.
    pub route: Route,
    /// The PNG.
    pub bytes: Arc<[u8]>,
}

/// A writer's own words for whoever came to an address that leads nowhere.
#[derive(Debug, Clone)]
pub struct Lost {
    /// Its heading, when they give one.
    pub title: Option<String>,
    /// The words.
    pub intro: Arc<Prose>,
}

/// Writings that are to be read one after the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Series {
    /// Its name, as its first part has it.
    pub name: String,
    /// Its parts, the first one first.
    pub parts: Vec<WritingId>,
}

/// Whether a writing is dated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Dated, listed newest first, in the feed.
    Post(Date),
    /// Undated, at its own route, linked from the header.
    Page,
}

/// A post or page.
#[derive(Debug, Clone)]
pub struct Writing {
    /// Post or page.
    pub form: Form,
    /// The day its writer says it was last changed.
    pub updated: Option<Date>,
    /// Where it lives.
    pub route: Route,
    /// Its title, from front matter, its first heading or its name.
    pub title: String,
    /// One sentence about it.
    pub description: Option<String>,
    /// The picture its writer chose to show beside a link to it.
    pub image: Option<Route>,
    /// Whether it opens with a list of its headings, when its writer says.
    pub contents: Option<bool>,
    /// Its body, without the heading that gave its title.
    pub doc: Arc<Prose>,
    /// The section it belongs to.
    pub section: Option<SectionId>,
    /// The file it came from.
    pub source: Path,
    /// The look it is shown in.
    pub look: Look,
    /// The language it is written in: its own, its section's or the site's.
    pub lang: Option<Lang>,
    /// Its tags, each once.
    pub tags: Vec<TagId>,
}

impl Form {
    /// The date of a post.
    #[must_use]
    pub fn date(self) -> Option<Date> {
        match self {
            Self::Post(date) => Some(date),
            Self::Page => None,
        }
    }
}

impl Writing {
    /// The day it last changed: the one its writer says, or else its date.
    #[must_use]
    pub fn changed(&self) -> Option<Date> {
        self.updated.or_else(|| self.date())
    }

    /// Its date, for posts.
    #[must_use]
    pub fn date(&self) -> Option<Date> {
        self.form.date()
    }
}

/// A folder of writings.
#[derive(Debug, Clone)]
pub struct Section {
    /// Where its list lives.
    pub route: Route,
    /// Its title, from its `_readme.md` heading or its folder name.
    pub title: String,
    /// One sentence about it.
    pub description: Option<String>,
    /// The picture its writer chose to show beside a link to it.
    pub image: Option<Route>,
    /// The look of its page.
    pub look: Look,
    /// The language it is written in: its own or the site's.
    pub lang: Option<Lang>,
    /// The sections right under it, by title.
    pub children: Vec<SectionId>,
    /// What its readme says, or the page of its name.
    pub intro: Option<Arc<Prose>>,
    /// Its writings, dated ones newest first, then the rest by title.
    pub writings: List,
    /// The folder.
    pub source: Path,
}

/// A picture, served as it was sent less its metadata.
#[derive(Debug, Clone)]
pub struct Picture {
    /// Where it is served.
    pub route: Route,
    /// What kind of image it is.
    pub media: Media,
    /// Its bytes, without camera data or editor text.
    pub bytes: Arc<[u8]>,
    /// The file it came from.
    pub source: Path,
    /// Its width and height in pixels, when ink could read them.
    pub size: Option<(u32, u32)>,
    /// The colour of its box until it is there; `None` when the page shows through it, or ink did not decode it.
    pub tint: Option<Tint>,
    /// Smaller copies for narrow screens, narrowest first.
    pub variants: Vec<Variant>,
    /// How a feed shows it, where mail programs may read it.
    pub mailed: Mailed,
    /// The one that stands in for it when the reader prefers dark, by where that is served.
    pub dark: Option<Route>,
}

/// A file to take home, served as it was sent.
#[derive(Debug, Clone)]
pub struct File {
    /// Where it is served.
    pub route: Route,
    /// What kind of file it is.
    pub media: Media,
    /// Its bytes.
    pub bytes: Arc<[u8]>,
    /// The file it came from.
    pub source: Path,
}

/// A smaller copy of a picture.
#[derive(Debug, Clone)]
pub struct Variant {
    /// Where it is served.
    pub route: Route,
    /// Its width in pixels.
    pub width: u32,
    /// What kind of image it is.
    pub media: Media,
    /// Its bytes.
    pub bytes: Arc<[u8]>,
}
