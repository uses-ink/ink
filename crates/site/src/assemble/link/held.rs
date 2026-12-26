//! What is under the addresses of drafts, which only their own pages lead to.

use std::collections::BTreeSet;

use model::{Address, Local, Place, Route};

/// The pictures and files under the addresses of drafts.
#[derive(Debug)]
pub struct Held {
    routes: BTreeSet<Route>,
    /// Where the site is, for what a draft names by a whole address.
    site: Option<[Address; 2]>,
}

impl Held {
    /// These ones, of a site not yet said where.
    pub fn of<'a>(routes: impl Iterator<Item = &'a Route>) -> Self {
        Self { routes: routes.cloned().collect(), site: None }
    }

    /// Takes in more of them.
    pub fn extend<'a>(&mut self, routes: impl Iterator<Item = &'a Route>) {
        self.routes.extend(routes.cloned());
    }

    /// The same, of a site at `site`.
    pub fn at(&mut self, site: [&Address; 2]) {
        self.site = Some(site.map(Clone::clone));
    }

    /// The one under the address of `draft` that a link of it leads to.
    pub fn under(&self, draft: &Route, to: &Local) -> Option<Route> {
        let path = match &to.place {
            Some(Place::At(path)) => Some(Route::kept(path)),
            _ => None,
        };
        let mut files = [to.route(), path].into_iter().flatten();
        files.find_map(|file| Some(draft.holding(&file)).filter(|held| self.routes.contains(held)))
    }

    /// [`Self::under`] what a whole address names, when it is one of this site.
    pub fn named(&self, draft: &Route, written: &str) -> Option<Route> {
        let to = self.site.as_ref()?.iter().find_map(|site| site.beside(&site.parsed(written)?))?;
        self.under(draft, &to)
    }
}
