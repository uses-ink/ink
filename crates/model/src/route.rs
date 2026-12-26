#[cfg(test)]
mod tests;

use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::{Path, PathError, Place, Slug, Stamp};

/// An address on a site, always starting with `/`: `/notes/gears/` for a page, `/feed.xml` for a file.
///
/// Shared, because the report, the notes, the links and the pages all hold it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Route(Arc<Spelled>);

/// A route, with the ways it is written.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Spelled {
    /// First, so that routes sort by it.
    text: String,
    href: String,
    place: Place,
    page: bool,
}

/// What a site has at an address a reader asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lead {
    /// The file of this route.
    Here(Route),
    /// Nothing, and a page at the same address with a final `/`.
    Page(Route),
}

/// Why a text is not a [`Route`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RouteError {
    /// Does not start at the root of the site.
    #[error("the address does not start with /")]
    Relative,
    /// What follows is no path.
    #[error(transparent)]
    Path(#[from] PathError),
}

impl FromStr for Route {
    type Err = RouteError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let inner = text.strip_prefix('/').ok_or(RouteError::Relative)?;
        Ok(match inner.strip_suffix('/') {
            _ if inner.is_empty() => Self::home(),
            Some(page) => Self::under(&page.parse()?),
            None => Self::kept(&inner.parse()?),
        })
    }
}

impl Route {
    /// The longest path of a file on a site, in bytes: half of what Linux takes, so the other half is left for where the site is
    /// put.
    pub const LONGEST: usize = 2048;
    /// What a path keeps as written; everything else is percent-encoded.
    const KEPT: &'static AsciiSet = &NON_ALPHANUMERIC.remove(b'/').remove(b'-').remove(b'.').remove(b'_').remove(b'~');
    const INDEX: &'static str = "index.html";
    /// What the address of every draft begins with.
    const DRAFTS: &'static str = "/drafts/";

    fn new(place: Place, page: bool) -> Self {
        let text = match &place {
            Place::Root => "/".to_owned(),
            Place::At(path) if page => format!("/{path}/"),
            Place::At(path) => format!("/{path}"),
        };
        let href = Self::encoded(&text).to_string();
        Self(Arc::new(Spelled { text, href, place, page }))
    }

    /// A path, or a part of one, as a link holds it.
    pub(crate) fn encoded(path: &str) -> impl fmt::Display {
        utf8_percent_encode(path, Self::KEPT)
    }

    /// The home page, `/`.
    #[must_use]
    pub fn home() -> Self {
        Self::new(Place::Root, true)
    }

    /// A page under these slugs, ending with `/`; the home page under none.
    #[must_use]
    pub fn page<'a>(slugs: impl IntoIterator<Item = &'a Slug>) -> Self {
        Self::new(Path::of(slugs).map_or(Place::Root, Place::At), true)
    }

    /// A file at the root of the site: `/feed.xml`.
    #[must_use]
    pub fn file(name: &'static str) -> Self {
        Self::new(Place::At(Path::made(format_args!("{name}"))), false)
    }

    /// The page that lists the tags of a site.
    #[must_use]
    pub fn tags() -> Self {
        Self::new(Place::At(Path::made(format_args!("tags"))), true)
    }

    /// The page of a tag: `/tags/bikes/`.
    #[must_use]
    pub fn tag(slug: &Slug) -> Self {
        Self::new(Place::At(Path::made(format_args!("tags/{slug}"))), true)
    }

    /// The page of a draft, named by the first 16 of these bytes: `/drafts/0f3a…/`.
    pub(crate) fn draft(name: &[u8; 32]) -> Self {
        let name = name.iter().take(16).fold(String::new(), |name, byte| name + &format!("{byte:02x}"));
        Self::new(Place::At(Path::made(format_args!("{}{name}", &Self::DRAFTS[1..]))), true)
    }

    /// Where a browser brings the key of a preview shared on a network, under a name no site can have.
    #[must_use]
    pub fn door(key: &str) -> Self {
        Self::new(Place::At(Path::made(format_args!(".ink/key/{key}"))), false)
    }

    /// The route as a log may hold it: whoever reads one learns the address of no draft.
    #[must_use]
    pub fn logged(&self) -> &str {
        if self.0.text.starts_with(Self::DRAFTS) { Self::DRAFTS } else { &self.0.text }
    }

    /// The page a list at this route goes on at, the first being 1: `/notes/page/2/`.
    #[must_use]
    pub fn leaf(&self, n: usize) -> Self {
        let path = match &self.0.place {
            Place::Root => Path::made(format_args!("page/{n}")),
            Place::At(path) => Path::made(format_args!("{path}/page/{n}")),
        };
        Self::new(Place::At(path), true)
    }

    /// A file of ink's own, named by what it holds: `/ink/quiet.0f3a91c2d4e5.css`.
    #[must_use]
    pub fn stamped(name: &'static str, stamp: Stamp, extension: &'static str) -> Self {
        Self::new(Place::At(Path::made(format_args!("ink/{name}.{stamp}.{extension}"))), false)
    }

    /// A file kept at the path it had in the folder: `/pics/canal.jpg`. `a/index.html` is the file of `/a/`: one
    /// file, one route.
    #[must_use]
    pub fn kept(path: &Path) -> Self {
        if path.name() == Self::INDEX {
            return path.parent().as_ref().map_or_else(Self::home, Self::under);
        }
        Self::new(Place::At(path.clone()), false)
    }

    /// The page whose address is this path: `/notes/gears/`. `/a/index.html/` is `/a/` as well.
    #[must_use]
    pub fn under(path: &Path) -> Self {
        if path.name() == Self::INDEX {
            return Self::kept(path);
        }
        Self::new(Place::At(path.clone()), true)
    }

    /// The route a browser asks for with this path, percent-encoded as it sends it.
    #[must_use]
    pub fn asked(path: &str) -> Option<Self> {
        Path::unescaped(path)?.parse().ok()
    }

    /// Where a path a browser asks for leads on a site that has the routes `has` says it has.
    pub fn lead(path: &str, has: impl Fn(&Self) -> bool) -> Option<Lead> {
        let asked = Self::asked(path)?;
        if has(&asked) {
            return Some(Lead::Here(asked));
        }
        asked.paged().filter(has).map(Lead::Page)
    }

    /// The page at this route when it is a file's: `/a/` for `/a`.
    #[must_use]
    pub fn paged(&self) -> Option<Self> {
        (!self.0.page).then(|| Self::new(self.0.place.clone(), true))
    }

    /// The last part of it: `gears` of `/notes/gears/`; `None` for the home page.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        match &self.0.place {
            Place::Root => None,
            Place::At(path) => Some(path.name()),
        }
    }

    /// The route as written, unencoded.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0.text
    }

    /// The route percent-encoded, keeping `/`.
    #[must_use]
    pub fn href(&self) -> &str {
        &self.0.href
    }

    /// The file its bytes go in, in the folder of the site: `notes/gears/index.html` or `feed.xml`.
    #[must_use]
    pub fn output(&self) -> Path {
        match &self.0.place {
            Place::Root => Path::made(format_args!("{}", Self::INDEX)),
            Place::At(path) if self.0.page => Path::made(format_args!("{path}/{}", Self::INDEX)),
            Place::At(path) => path.clone(),
        }
    }
}

impl unspliced::AsUrl for Route {
    fn url(&self) -> unspliced::Url<'_> {
        // The encoded route starts with `/`, so no scheme is read into it and the check cannot refuse it.
        unspliced::Url::checked(&self.0.href).unwrap_or(unspliced::Url::new("/"))
    }
}

impl fmt::Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.text)
    }
}
