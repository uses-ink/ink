use std::borrow::Cow;
use std::collections::BTreeMap;

use model::{Address, Anchor, Href, Local, Media, Path, Place, Reference, Route};
use pulldown_cmark::Options;
use site::Feed;

use crate::anchors::Anchors;
use crate::config::Config;
use crate::engine::Program;

/// Where every file went, by all it can be called.
pub struct Index<'a> {
    program: &'static dyn Program,
    config: &'a Config,
    address: Address,
    /// The folder of the host its addresses begin with.
    folder: Option<Path>,
    /// The addresses its feed had.
    feeds: &'a [Route],
    files: BTreeMap<&'a Path, Path>,
    routes: BTreeMap<Route, &'a Path>,
    names: BTreeMap<String, Named<'a>>,
    /// The address each page had.
    old: BTreeMap<&'a Path, Route>,
    anchors: BTreeMap<&'a Path, Anchors>,
}

/// What has a name in any folder.
struct Named<'a> {
    /// The file nearest to the root.
    near: &'a Path,
    /// The writings, as far as two of them.
    pages: Vec<&'a Path>,
}

/// A page on its way, by all it is called.
pub struct Known<'a> {
    /// The file it was.
    pub from: &'a Path,
    /// The file it is.
    pub to: &'a Path,
    /// The address it had.
    pub route: Option<Route>,
    /// Those it had before.
    pub aliases: Vec<Route>,
    /// What else a link may call it.
    pub names: Vec<String>,
    /// The places in it.
    pub anchors: Option<Anchors>,
}

impl<'a> Index<'a> {
    /// The index file of a folder, in either program.
    const INDEXES: [&'static str; 3] = ["index.md", "_index.md", "index.markdown"];
    const EXTENSIONS: [&'static str; 2] = [".md", ".markdown"];

    /// An empty one for a site at `address`, whose feed was at `feeds`.
    pub fn new(program: &'static dyn Program, config: &'a Config, address: Address, feeds: &'a [Route]) -> Self {
        let (files, routes, names) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        let (old, anchors) = (BTreeMap::new(), BTreeMap::new());
        Self { program, config, address, folder: config.folder(), feeds, files, routes, names, old, anchors }
    }

    /// Adds a file.
    pub fn add(&mut self, Known { from, to, route, aliases, names, anchors }: Known<'a>) {
        let written = anchors.is_some();
        self.files.insert(from, to.clone());
        self.anchors.extend(anchors.map(|anchors| (from, anchors)));
        for alias in aliases {
            self.routes.entry(alias).or_insert(from);
        }
        self.old.extend(route.clone().map(|route| (from, route)));
        self.routes.extend(route.map(|route| (route, from)));
        // The page of a folder is called by it.
        let folder = from.parent().filter(|_| Self::INDEXES.contains(&from.name()));
        let folder = folder.as_ref().map(Path::name);
        for name in names.iter().map(String::as_str).chain([from.name(), from.stem()]).chain(folder) {
            let named = self.names.entry(name.to_lowercase()).or_insert(Named { near: from, pages: Vec::new() });
            if from.depth() < named.near.depth() {
                named.near = from;
            }
            if written && named.pages.len() < 2 && named.pages.last() != Some(&from) {
                named.pages.push(from);
            }
        }
    }

    /// What a link of a file should say now: `None` when it leads out of the folder, to its own page or to nothing.
    pub fn link(&self, from: &Path, written: &str) -> Option<String> {
        // Zola and Astro have a sign for the folder of what is written.
        let rooted = written.strip_prefix('@').or(written.strip_prefix('~')).filter(|rest| rest.starts_with('/'));
        let written = rooted.unwrap_or(written);
        if let Ok(Reference::Here(name)) = self.address.read(from, written) {
            return Some(Href::here(self.anchors.get(from)?.at(&name)?).to_string());
        }
        // The feed has one address with ink.
        let feeds = |local: &Local| local.route().is_some_and(|route| self.feeds.contains(&route));
        if let Ok(Reference::Local(local)) = self.address.read(from, written)
            && (feeds(&local) || self.within(&local).is_some_and(|local| feeds(&local)))
        {
            return Some(Feed::place().to_string());
        }
        let (found, anchor) = self.found(from, written)?;
        self.href(from, found, anchor.as_ref())
    }

    /// The address of a picture that stands for a page where a link to it is shown; `None` for a kind such places do not know.
    pub fn picture(&self, from: &Path, written: &str) -> Option<String> {
        let called = || {
            let named = self.program.options().contains(Options::ENABLE_WIKILINKS);
            // One word may be the name of a file without its end.
            self.called(written).filter(|path| named && written.to_lowercase().ends_with(&path.name().to_lowercase()))
        };
        let found = self.found(from, written).map(|(found, _)| found).or_else(called)?;
        Media::picture(&found.extension()?).filter(|media| media.previews())?;
        self.href(from, found, None)
    }

    /// The file a link leads to, and the place in it.
    fn found(&self, from: &Path, written: &str) -> Option<(&'a Path, Option<Anchor>)> {
        // An address is relative to the page's own, which is a folder in the address of its file.
        let page = |folder: Path| Place::At(folder).inside(from.name()).ok();
        let inside = from.sibling(from.stem()).and_then(page);
        let old = self.old.get(from).and_then(|route| route.as_str().trim_matches('/').parse().ok()).and_then(page);
        let near = std::iter::once(from).chain(inside.as_ref()).chain(old.as_ref());
        let mut near = near.map(|page| (page, Cow::Borrowed(written))).chain(self.rooted(from, written));
        let found = near.find_map(|(page, written)| {
            let local = match self.address.read(page, &written) {
                Ok(Reference::Local(local)) => local,
                _ => self.address.inside(&written)?,
            };
            let below = || self.find(&self.within(&local)?);
            Some((self.find(&local).or_else(below)?, local.anchor))
        });
        found.or_else(|| self.named(written))
    }

    /// The same link from the root, where a program that finds pages by name looks last.
    fn rooted<'b>(&self, from: &'b Path, written: &str) -> Option<(&'b Path, Cow<'static, str>)> {
        let near = self.program.named() && !written.starts_with(['/', '.', '?']) && !written.contains("//");
        near.then(|| (from, Cow::Owned(format!("/{written}"))))
    }

    /// The page with this name alone, in whatever folder it is, when there is one and not two.
    fn named(&self, written: &str) -> Option<(&'a Path, Option<Anchor>)> {
        let alone = self.program.named() && !written.contains(['/', '?', ':']);
        let (name, anchor) = written.split_once('#').unwrap_or((written, ""));
        let [one] = self.names.get(&name.to_lowercase()).filter(|_| alone)?.pages.as_slice() else { return None };
        Some((*one, Some(anchor).filter(|anchor| !anchor.is_empty()).map(Anchor::from_text)))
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
        self.href(from, self.called(name)?, anchor.as_ref())
    }

    /// The file at a place, or that with this name wherever it is; of two the one nearest to the root:
    /// <https://help.obsidian.md/links>
    fn called(&self, name: &str) -> Option<&'a Path> {
        let place = Place::typed(name).ok();
        let whole = place.and_then(|place| self.near(&place));
        whole.or_else(|| Some(self.names.get(&name.split('/').next_back()?.to_lowercase())?.near))
    }

    fn href(&self, from: &Path, to: &Path, anchor: Option<&Anchor>) -> Option<String> {
        let href = Href::between(self.files.get(from)?, self.files.get(to)?).typed();
        let anchor = anchor.map(|name| self.anchors.get(to).and_then(|anchors| anchors.at(name)).unwrap_or(name));
        Some(anchor.map_or(href.clone(), |anchor| format!("{href}#{anchor}")))
    }

    /// The same without the folder all of the site is in.
    fn within(&self, local: &Local) -> Option<Local> {
        let (folder, Place::At(path)) = (self.folder.as_ref()?, local.place.as_ref()?) else { return None };
        let place = if path == folder { Place::Root } else { Place::At(path.below(folder.as_str())?) };
        Some(Local { place: Some(place), ..local.clone() })
    }

    fn find(&self, local: &Local) -> Option<&'a Path> {
        let roots = self.config.roots.iter().map(|root| root.place.clone());
        let mut places = std::iter::once(Place::Root).chain(roots).filter_map(|root| match local.place.as_ref()? {
            Place::Root => Some(root),
            Place::At(path) => Some(Place::At(root.under(path))),
        });
        places.find_map(|place| self.near(&place)).or_else(|| {
            let route = local.route()?;
            let paged = || self.routes.get(&route.paged()?);
            // A server finds the page without the end of its name.
            let ended = || match local.place.as_ref()? {
                Place::At(path) => self.routes.get(&Route::kept(&path.sibling(&format!("{}.html", path.name()))?)),
                Place::Root => None,
            };
            self.routes.get(&route).or_else(paged).or_else(ended).copied()
        })
    }

    /// The file at a place, that with an extension left out, or the page of a folder.
    fn near(&self, place: &Place) -> Option<&'a Path> {
        let known = |path: Path| self.files.get_key_value(&path).map(|(path, _)| *path);
        let itself = || match place {
            Place::Root => None,
            Place::At(path) => known(path.clone()).or_else(|| {
                let longer = |end: &&str| known(path.sibling(&[path.name(), *end].concat())?);
                // The page made of a file, beside it.
                let made = || {
                    let page = path.extension().filter(|end| end == "html").and(path.sibling(path.stem()))?;
                    Self::EXTENSIONS.iter().find_map(|end| known(page.sibling(&[page.name(), *end].concat())?))
                };
                Self::EXTENSIONS.iter().find_map(longer).or_else(made)
            }),
        };
        itself().or_else(|| Self::INDEXES.iter().find_map(|index| known(place.inside(index).ok()?)))
    }
}
