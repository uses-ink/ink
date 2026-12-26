mod anchors;
mod held;
mod names;
mod near;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use model::{
    Address, Diagnostic, Either, FileId, Guess, Href, Key, Link, Local, Media, Misfit, Name, Off, Path, Picture, Place,
    Problem, Report, Route, Special,
};

use super::alias::Aliases;
use super::said::{Chosen, Said, Target};
use super::section::Sections;
use super::text::Text;
use super::writing::Placed;
use crate::markdown::Ref;
use crate::table::Typed;
use anchors::Anchors;
use held::Held;
pub use names::Names;

/// Everything a link may point at: files and folders by path, and every address of the site.
pub struct Links {
    routes: BTreeMap<Path, Route>,
    addresses: BTreeSet<Route>,
    pages: BTreeMap<Route, Anchors>,
    pictures: BTreeSet<Route>,
    /// The pictures that may be shown beside a link elsewhere.
    previews: BTreeSet<Route>,
    /// The files that were sent and have no address, and why.
    off: BTreeMap<Path, Off>,
    /// Drafts, which nothing but themselves may lead to.
    drafts: BTreeMap<Path, Route>,
    /// The pictures and files under the addresses of drafts.
    held: Held,
    names: Names,
    /// How many broken links still get a guess at what was meant: each looks at every name of the site.
    guesses: Cell<usize>,
}

impl Links {
    /// The routes of writings, pictures, sections and ink's own files, the anchors of every page, and what
    /// `report` says of the files that have none.
    pub fn new(
        placed: &[Placed],
        sections: &Sections,
        pictures: &[Picture],
        home: Option<&Text<FileId>>,
        aliases: &Aliases,
        names: Names,
        report: &Report,
    ) -> Self {
        let mut routes: BTreeMap<Path, Route> = BTreeMap::new();
        routes.extend(placed.iter().map(|w| (w.text.path.clone(), w.route.clone())));
        routes.extend(pictures.iter().filter(|p| !p.shut).map(|p| (p.source.clone(), p.route.clone())));
        let held = Held::of(pictures.iter().filter(|p| p.shut).map(|p| &p.route));
        routes.extend(sections.routes().map(|(folder, route)| (folder.clone(), route.clone())));
        let mut pages: BTreeMap<Route, Anchors> =
            placed.iter().map(|w| (w.route.clone(), Anchors::of(Some(&w.title), &w.text))).collect();
        let opened = sections.iter().filter_map(|section| Some((section.route.clone(), section.readme.as_ref()?)));
        for (route, readme) in opened.chain(home.map(|home| (Route::home(), home))) {
            routes.insert(readme.path.clone(), route.clone());
            pages.insert(route, Anchors::of(readme.title.as_deref(), readme));
        }
        let mut addresses: BTreeSet<Route> = routes.values().cloned().collect();
        addresses.extend(aliases.0.iter().map(|(from, _)| from.clone()));
        let previews = pictures.iter().filter(|p| p.media.previews()).map(|p| p.route.clone()).collect();
        let pictures = pictures.iter().map(|p| p.route.clone()).collect();
        let off = report.files().iter().filter_map(|file| match &file.name {
            Name::Path(path) => Some((path.clone(), file.fate.off()?)),
            Name::Other(_) => None,
        });
        let (off, drafts, guesses) = (off.collect(), BTreeMap::new(), Cell::new(0));
        Self { routes, addresses, pages, pictures, previews, off, drafts, held, names, guesses }
    }

    /// These drafts may lead to their own top, and to the files under their addresses, on the site at `site`.
    pub fn hiding(mut self, drafts: &[Placed], site: [&Address; 2]) -> Self {
        self.held.at(site);
        self.drafts.extend(drafts.iter().map(|draft| (draft.text.path.clone(), draft.route.clone())));
        let anchors = |draft: &Placed| (draft.route.clone(), Anchors::of(Some(&draft.title), &draft.text));
        self.pages.extend(drafts.iter().map(anchors));
        self
    }

    /// These files may be linked to as well.
    pub fn carrying(mut self, files: &[model::File]) -> Self {
        let (shut, open): (Vec<_>, Vec<_>) = files.iter().partition(|file| file.shut);
        self.held.extend(shut.into_iter().map(|file| &file.route));
        self.addresses.extend(open.iter().map(|file| file.route.clone()));
        self.routes.extend(open.into_iter().map(|file| (file.source.clone(), file.route.clone())));
        self
    }

    /// These addresses may be linked to as well.
    pub fn and(mut self, routes: impl Iterator<Item = Route>) -> Self {
        self.addresses.extend(routes);
        self
    }

    /// Tells the first `most` broken links what was probably meant.
    pub fn guessing(self, most: usize) -> Self {
        Self { guesses: Cell::new(most), ..self }
    }

    /// What each link of a text leads to, in reading order; one to nothing gets a note.
    pub fn resolve(&self, text: &Said) -> (Vec<Target>, Vec<Diagnostic>) {
        let (own, mut notes) = (Anchors { top: None, inside: Arc::clone(&text.anchors) }, Vec::new());
        let targets = text.refs.iter().map(|target| match target {
            Ref::Silent(target, pictures) => {
                let link = self.link(target, &text.path, &own, &mut notes);
                let name = self.names.of(&link, text);
                let said = name.as_ref().map(|name| &name.text);
                notes.extend(pictures.iter().map(|spot| spot.note(Problem::PictureAlt(said.cloned()))));
                Target { link, name }
            }
            target => Target { link: self.link(target, &text.path, &own, &mut notes), name: None },
        });
        (targets.collect(), notes)
    }

    /// What one link in the file at `from`, which has its `own` anchors, leads to.
    fn link(&self, target: &Ref, from: &Path, own: &Anchors, notes: &mut Vec<Diagnostic>) -> Link {
        match target {
            Ref::Silent(target, _) => self.link(target, from, own, notes),
            Ref::Web(url) => {
                let under = self.drafts.get(from).and_then(|draft| self.held.named(draft, url.as_str()));
                under.map_or_else(|| Link::Web(url.clone()), |held| Link::Route(held, None))
            }
            Ref::Gone => Link::Gone,
            Ref::Here(anchor, spot) => {
                if own.inside.contains(anchor) {
                    return Link::Anchor(anchor.clone());
                }
                let here = self.routes.get(from).or_else(|| self.drafts.get(from));
                if let Some(here) =
                    here.filter(|here| self.pages.get(here).is_some_and(|p| p.top.as_ref() == Some(anchor)))
                {
                    return Link::Route(here.clone(), None);
                }
                let near = self.heading(anchor, own);
                notes.push(spot.note(Problem::LinkAnchor(Guess { written: Href::here(anchor).to_string(), near })));
                Link::Gone
            }
            Ref::Local { to, shown, written, spot } => {
                let Some(route) = self.find(from, to) else {
                    // Only what is shown and is no picture can be linked from here and have no address.
                    notes.push(spot.note(if *shown && self.unlinked(to) {
                        Problem::PicturePage { link: written.clone() }
                    } else {
                        self.missing(from, to, written.clone())
                    }));
                    return Link::Gone;
                };
                if *shown && !self.pictures.contains(&route) {
                    notes.push(spot.note(Problem::PicturePage { link: written.clone() }));
                    return Link::Gone;
                }
                let Some(anchor) = &to.anchor else { return Link::Route(route, None) };
                let page = self.pages.get(&route);
                page.and_then(|page| page.link(&route, anchor)).unwrap_or_else(|| {
                    let near = page.map(|page| self.heading(anchor, page)).unwrap_or_default();
                    notes.push(spot.note(Problem::LinkAnchor(Guess { written: written.clone(), near })));
                    Link::Route(route, None)
                })
            }
        }
    }

    /// The route of the picture the front matter of `from` names.
    ///
    /// # Errors
    /// Why it names none that may be shown elsewhere.
    pub fn image(
        &self,
        from: &Path,
        Chosen { written: Typed { value: written, .. }, to }: &Chosen,
    ) -> Result<Route, Problem> {
        let misfit = || {
            let kinds = Media::PREVIEWS.map(Media::name);
            let wanted = format!("a {} of this folder, like pics/a.jpg", Either(&kinds));
            Problem::FrontValue(Misfit { key: Key::Image, text: written.clone(), wanted })
        };
        let Some(to) = to else { return Err(misfit()) };
        match self.find(from, to) {
            Some(route) if self.previews.contains(&route) => Ok(route),
            Some(_) => Err(misfit()),
            None if self.unlinked(to) => Err(misfit()),
            None => Err(self.missing(from, to, written.clone())),
        }
    }

    /// The route of what a link in the file at `from` leads to: what a draft holds, then an address of the site, then
    /// a file or folder.
    fn find(&self, from: &Path, to: &Local) -> Option<Route> {
        if let Some(held) = self.drafts.get(from).and_then(|draft| self.held.under(draft, to)) {
            return Some(held);
        }
        if let Some(route) = to.route().filter(|route| self.addresses.contains(route)) {
            return Some(route);
        }
        match to.place.as_ref()? {
            Place::Root => Some(Route::home()),
            Place::At(path) => self.routes.get(path).cloned().or_else(|| self.readme(path)),
        }
    }

    /// Whether it names a file that nothing was taken to show or link to.
    fn unlinked(&self, to: &Local) -> bool {
        matches!(&to.place, Some(Place::At(path)) if self.off.get(path) == Some(&Off::Unlinked))
    }

    /// The page a readme that is not on the site would have opened.
    fn readme(&self, path: &Path) -> Option<Route> {
        Special::of(path).filter(|special| *special == Special::Readme)?;
        path.parent().map_or_else(|| Some(Route::home()), |folder| self.routes.get(&folder).cloned())
    }
}
