use exn::OptionExt as _;
use std::collections::{BTreeMap, btree_map::Entry};

use crate::{Failed, Findable, Media, Route, Size};

/// How long a browser may keep a file before it asks for it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum Keep {
    /// It asks every time: another build may put something else there.
    Ask,
    /// For good: the name says what the file holds.
    Forever,
}

/// One file of a built site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    /// What kind of file it is.
    pub media: Media,
    /// How long a browser may keep it.
    pub keep: Keep,
    /// Whether it is a page of the site to be read, not one that only leads on or says that nothing is there.
    pub page: bool,
    /// Whether it is only for who has its address: a browser is told to say nothing of it, and no one counts it.
    pub shut: bool,
    /// Its bytes.
    pub bytes: std::sync::Arc<[u8]>,
}

/// Every file of a built site, by route, sorted, up to a size the host sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifacts {
    files: BTreeMap<Route, Artifact>,
    left: u64,
    limit: u64,
    /// What a search of the site reads, which has no address; `None` for a site that is not searched.
    pub findable: Option<Findable>,
}

impl Artifacts {
    /// An empty site that may hold `limit` bytes.
    #[must_use]
    pub fn within(limit: u64) -> Self {
        Self { files: BTreeMap::new(), left: limit, limit, findable: None }
    }

    /// Adds a file another build may change.
    ///
    /// # Errors
    /// When the route has a file already, or the site would pass its size limit.
    pub fn put(
        &mut self,
        route: Route,
        media: Media,
        bytes: impl Into<std::sync::Arc<[u8]>>,
    ) -> exn::Result<(), Failed> {
        self.add(route, Artifact { media, keep: Keep::Ask, page: false, shut: false, bytes: bytes.into() })
    }

    /// Adds a page to be read.
    ///
    /// # Errors
    /// As [`put`](Self::put).
    pub fn page(&mut self, route: Route, html: String) -> exn::Result<(), Failed> {
        let bytes = html.into_bytes().into();
        self.add(route, Artifact { media: Media::Html, keep: Keep::Ask, page: true, shut: false, bytes })
    }

    /// Adds a file of a page that is only for who has its address.
    ///
    /// # Errors
    /// As [`put`](Self::put).
    pub fn shut(
        &mut self,
        route: Route,
        media: Media,
        bytes: impl Into<std::sync::Arc<[u8]>>,
    ) -> exn::Result<(), Failed> {
        self.add(route, Artifact { media, keep: Keep::Ask, page: false, shut: true, bytes: bytes.into() })
    }

    /// Adds a file whose route says what it holds, as [`Route::stamped`] does. The same file twice is there once.
    ///
    /// # Errors
    /// As [`put`](Self::put).
    pub fn keep(
        &mut self,
        route: Route,
        media: Media,
        bytes: impl Into<std::sync::Arc<[u8]>>,
    ) -> exn::Result<(), Failed> {
        self.add(route, Artifact { media, keep: Keep::Forever, page: false, shut: false, bytes: bytes.into() })
    }

    fn add(&mut self, route: Route, artifact: Artifact) -> exn::Result<(), Failed> {
        match self.files.entry(route) {
            Entry::Vacant(free) => {
                let size = u64::try_from(artifact.bytes.len()).unwrap_or(u64::MAX);
                let left = self.left.checked_sub(size).ok_or_raise(|| Failed::Full { limit: Size(self.limit) })?;
                free.insert(artifact);
                self.left = left;
                Ok(())
            }
            Entry::Occupied(there) if artifact.keep == Keep::Forever && *there.get() == artifact => Ok(()),
            Entry::Occupied(taken) => exn::bail!(Failed::Taken { route: taken.key().clone() }),
        }
    }

    /// The file at a route.
    #[must_use]
    pub fn get(&self, route: &Route) -> Option<&Artifact> {
        self.files.get(route)
    }

    /// Every file, by route.
    pub fn iter(&self) -> impl Iterator<Item = (&Route, &Artifact)> {
        self.files.iter()
    }

    /// How many files.
    #[must_use]
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::Artifacts;
    use crate::{Media, Route};

    #[test]
    fn the_same_file_twice_needs_no_more_room() {
        let mut files = Artifacts::within(4);
        let sheet = || Route::file("a.css");
        files.keep(sheet(), Media::Css, *b"1234").unwrap();
        files.keep(sheet(), Media::Css, *b"1234").unwrap();
        assert!(files.keep(Route::file("b.css"), Media::Css, *b"1").is_err());
        assert!(files.keep(sheet(), Media::Css, *b"4321").is_err());
    }
}
