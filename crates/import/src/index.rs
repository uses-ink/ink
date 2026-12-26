use std::collections::BTreeMap;

use model::{Address, Anchor, Href, Local, Path, Place, Reference, Route};

use crate::engine::Engine;

/// Where every file went, by all it can be called.
pub struct Index<'a> {
    engine: Engine,
    address: Address,
    files: BTreeMap<&'a Path, Path>,
    routes: BTreeMap<Route, &'a Path>,
    names: BTreeMap<String, &'a Path>,
}

impl<'a> Index<'a> {
    /// The index file of a folder, in either program.
    const INDEXES: [&'static str; 3] = ["index.md", "_index.md", "index.markdown"];
    const EXTENSIONS: [&'static str; 2] = [".md", ".markdown"];

    /// An empty one for a site at `address`.
    pub fn new(engine: Engine, address: Address) -> Self {
        let (files, routes, names) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        Self { engine, address, files, routes, names }
    }

    /// Adds a file, where it went, the address it had and what else it is called.
    pub fn add(&mut self, from: &'a Path, to: &Path, route: Option<Route>, names: &[String]) {
        self.files.insert(from, to.clone());
        self.routes.extend(route.map(|route| (route, from)));
        for name in names.iter().map(String::as_str).chain([from.name(), from.stem()]) {
            // Of two notes with one name, the one nearest to the root, as Obsidian has it.
            let near = |other: &mut &'a Path| {
                if from.depth() < other.depth() {
                    *other = from;
                }
            };
            self.names.entry(name.to_lowercase()).and_modify(near).or_insert(from);
        }
    }

    /// What a link of a file should say now: `None` when it leads out of the folder, to its own page or to nothing.
    pub fn link(&self, from: &Path, written: &str) -> Option<String> {
        // An address is relative to the page's own, which is a folder in the address of its file.
        let inside = from.sibling(from.stem()).and_then(|folder| Place::At(folder).inside(from.name()).ok());
        let from = std::iter::once(from).chain(inside.as_ref());
        let near = from.clone().find_map(|page| self.seen(page, written));
        // `ref` of Hugo names a file from the top of the content when there is none of that name by the page.
        let far = || {
            let top = (self.engine == Engine::Hugo).then(|| format!("/{written}"))?;
            self.seen(from.clone().next()?, &top)
        };
        let (found, anchor) = near.or_else(far)?;
        self.href(from.into_iter().next()?, found, anchor.as_ref())
    }

    /// The file a link of this page leads to, and the part of it.
    fn seen(&self, page: &Path, written: &str) -> Option<(&'a Path, Option<Anchor>)> {
        let local = match self.address.read(page, written) {
            Ok(Reference::Local(local)) => local,
            _ => self.address.inside(written)?,
        };
        Some((self.find(&local)?, local.anchor))
    }

    /// What a link to a note by its name should say.
    pub fn note(&self, from: &Path, written: &str) -> Option<String> {
        let (name, heading) = written.split_once('#').unwrap_or((written, ""));
        // The heading is the last of those it is under; one that starts with `^` names a block, which has no address.
        let heading = heading.split('#').next_back().filter(|heading| !heading.is_empty() && !heading.starts_with('^'));
        let anchor = heading.map(Anchor::from_text);
        let name = name.trim();
        if name.is_empty() {
            return anchor.as_ref().map(|anchor| Href::here(anchor).to_string());
        }
        let place = Place::typed(name).ok();
        let whole = place.and_then(|place| self.near(&place));
        let found = whole.or_else(|| {
            let last = name.split('/').next_back()?;
            self.names.get(&last.to_lowercase()).copied()
        })?;
        self.href(from, found, anchor.as_ref())
    }

    fn href(&self, from: &Path, to: &Path, anchor: Option<&Anchor>) -> Option<String> {
        let href = Href::between(self.files.get(from)?, self.files.get(to)?).typed();
        Some(anchor.map_or(href.clone(), |anchor| format!("{href}#{anchor}")))
    }

    fn find(&self, local: &Local) -> Option<&'a Path> {
        let roots = self.engine.roots().iter().filter_map(|root| root.parse().ok()).map(Place::At);
        let mut places = std::iter::once(Place::Root).chain(roots).filter_map(|root| match local.place.as_ref()? {
            Place::Root => Some(root),
            Place::At(path) => Some(Place::At(root.under(path))),
        });
        places.find_map(|place| self.near(&place)).or_else(|| {
            let route = local.route()?;
            let paged = route.paged();
            self.routes.get(&route).or_else(|| self.routes.get(&paged?)).copied()
        })
    }

    /// The file at a place, that with an extension left out, or the page of a folder.
    fn near(&self, place: &Place) -> Option<&'a Path> {
        let known = |path: Path| self.files.get_key_value(&path).map(|(path, _)| *path);
        let itself = || match place {
            Place::Root => None,
            Place::At(path) => known(path.clone()).or_else(|| {
                let longer = |end: &&str| known(path.sibling(&[path.name(), *end].concat())?);
                Self::EXTENSIONS.iter().find_map(longer)
            }),
        };
        itself().or_else(|| Self::INDEXES.iter().find_map(|index| known(place.inside(index).ok()?)))
    }
}
