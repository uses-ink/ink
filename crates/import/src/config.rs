mod feed;

use std::collections::BTreeMap;

use model::{Address, Key, Path, Place, Route, Special};
use site::Tree;
use url::Url;

use crate::engine::Program;
use crate::front::Own;
use crate::rule::Rule;
use crate::said::Said;
use crate::table::{Table, yaml};

/// What the settings of a program mean, as far as ink has a use for it.
#[derive(Debug, Default)]
pub struct Config {
    /// What ink has a setting for too.
    pub own: Own,
    /// Where the site is now, for links that name it whole.
    pub site: Option<Url>,
    /// The folder of that host it is in, when the settings say it apart.
    pub path: Option<String>,
    /// The folders whose files are the site, the first counting most.
    pub roots: Vec<Root>,
    /// The languages it is in.
    pub languages: Vec<String>,
    /// The one its addresses do not name.
    pub first: String,
    /// Whether a line that ends in a paragraph ends on the page too.
    pub breaks: bool,
    /// The folder of forms that texts are begun with, which are none themselves.
    pub forms: Option<Path>,
    /// The folder of a diary.
    pub diary: Option<Path>,
    /// How addresses are made.
    pub pattern: Option<String>,
    /// The same for the pages of one section or collection.
    pub patterns: BTreeMap<String, String>,
    /// The folders beginning with `_` that hold pages, and whether an address names them.
    pub collections: BTreeMap<String, bool>,
    /// Whether the names of files begin with a day that addresses leave out.
    pub dated: bool,
    /// What is said in one place of many files, and may keep them from readers.
    pub rules: Vec<Rule>,
    /// Where the feeds are.
    pub feeds: Vec<String>,
    /// The files it was read from.
    pub from: Vec<Path>,
    /// Those that are there and have a mistake, so nothing of them was taken.
    pub broken: Vec<Path>,
    /// The names of what ink takes nothing from: a theme, menus and the like.
    pub untaken: Vec<String>,
}

/// A folder whose files have addresses that do not name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    /// The folder.
    pub place: Place,
    /// Whether it is served as it is.
    pub served: bool,
    /// The language of what is in it.
    pub lang: Option<String>,
}

impl Root {
    /// One by its name in settings, where `.` is all there is.
    pub fn new(folder: &str) -> Option<Self> {
        Some(Self { place: Place::typed(folder).ok()?, served: false, lang: None })
    }

    /// The same, served as it is.
    pub fn served(self) -> Self {
        Self { served: true, ..self }
    }

    /// The same, for one language.
    pub fn of(self, lang: &str) -> Self {
        Self { lang: Some(lang.to_owned()), ..self }
    }

    /// A path in it, and how deep it is itself.
    fn below(&self, path: &Path) -> Option<(usize, Path)> {
        match &self.place {
            Place::Root => Some((0, path.clone())),
            Place::At(folder) => Some((folder.depth() + 1, path.below(folder.as_str())?)),
        }
    }
}

impl Config {
    /// That of a folder: empty when it has no settings, or none that can be read.
    pub fn of(program: &dyn Program, tree: &Tree) -> Self {
        let (mut said, mut from, mut broken) = (Said::default(), Vec::new(), Vec::new());
        for (place, path) in program.files(tree) {
            match tree.get(&path).and_then(|blob| Self::table(&path, &blob.bytes)) {
                Some(table) => {
                    said.add(&place, table);
                    from.push(path);
                }
                None => broken.push(path),
            }
        }
        let read = program.read(&mut said, tree);
        Self { from, broken, untaken: said.left(), ..read }
    }

    /// What a settings file says, unless it has a mistake. All of JSON is YAML.
    fn table(path: &Path, bytes: &[u8]) -> Option<Table> {
        let text = std::str::from_utf8(bytes).ok()?;
        if path.extension()? == "toml" { toml::from_str(text).ok() } else { yaml(text) }
    }

    /// Whether there is a settings file, sound or not.
    pub fn found(&self) -> bool {
        !self.from.is_empty() || !self.broken.is_empty()
    }

    /// What a file is called in the innermost of the folders that hold it.
    pub fn below(&self, path: &Path) -> Option<(Path, &Root)> {
        let held = self.roots.iter().rev().filter_map(|root| Some((root.below(path)?, root)));
        held.max_by_key(|((depth, _), _)| *depth).map(|((_, rest), root)| (rest, root))
    }

    /// The host the site is on now.
    pub fn address(&self) -> Option<Address> {
        self.site.as_ref()?.origin().ascii_serialization().parse().ok()
    }

    /// The folder of that host the site is in, which its addresses begin with.
    pub fn folder(&self) -> Option<Path> {
        self.path.as_deref().or_else(|| Some(self.site.as_ref()?.path()))?.trim_matches('/').parse().ok()
    }

    /// The settings as a file.
    pub fn file(&self, feeds: &[Route]) -> Option<(Path, Vec<u8>)> {
        let mut own = self.own.clone();
        own.list(Key::Aliases, feeds.iter().map(ToString::to_string).collect());
        let text = toml::to_string(&own).ok().filter(|_| !own.is_empty())?;
        Some((Special::Settings.path(), text.into_bytes()))
    }
}
