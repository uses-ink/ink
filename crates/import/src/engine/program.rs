use std::borrow::Cow;

use model::{Path, Route, Slug};
use pulldown_cmark::Options;
use site::Tree;

use crate::body::{Mark, Turn};
use crate::config::Config;
use crate::field::Field;
use crate::front::Front;
use crate::said::Said;
use crate::stand::Stand;
use crate::table::Value;

/// A folder of a program.
#[derive(Debug, Clone, Copy)]
pub struct Folder<'a> {
    /// Its files.
    pub tree: &'a Tree,
    /// Its settings.
    pub config: &'a Config,
}

impl Folder<'_> {
    /// Whether it has a file of settings, sound or not, and something in the folders these name.
    pub fn set(self) -> bool {
        let held = |path| self.config.below(path).is_some_and(|(_, root)| !root.served);
        self.config.found() && self.tree.iter().any(|(path, _)| held(path))
    }

    /// Whether it has a file whose name begins so; one that begins with a dot is only in the report.
    pub fn has(self, name: &str) -> bool {
        let skipped = self.tree.report().files().iter().map(|file| file.name.as_str());
        skipped.chain(self.tree.iter().map(|(path, _)| path.as_str())).any(|file| file.starts_with(name))
    }
}

/// A name in front matter, and whether by what is said there a page is not for everybody.
pub type Hiding = (&'static str, fn(&Value) -> bool);

/// What there is to know of a program, each thing with the page of its manual that says so. What one does not say of itself is
/// what most do.
pub trait Program: Sync + std::fmt::Debug {
    /// Whether a folder is for it.
    fn known(&self, folder: Folder<'_>) -> bool;

    /// The files its settings are in, each with the setting it is the text of: `""` when it holds all. What the first says counts.
    fn files(&self, _: &Tree) -> Vec<(String, Path)> {
        Vec::new()
    }

    /// Its settings in files whose names begin with a dot, which nobody else has a use for.
    fn hidden(&self) -> &'static [&'static str] {
        &[]
    }

    /// What its settings mean.
    fn read(&self, said: &mut Said, tree: &Tree) -> Config;

    /// Whether it is told by a program of the writer's own, which ink does not run, what its settings do not say.
    fn coded(&self) -> bool {
        false
    }

    /// Where a file goes in a folder of ink's; `None` when it is a part of the program and not of what was written.
    fn stand(&self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand>;

    /// The address a page had.
    fn route(&self, stand: &Stand, front: &Front, _: &Config) -> Option<Route> {
        let name = front.slug.as_deref().unwrap_or(&stand.name);
        if front.address.is_some() { front.own() } else { stand.address(name, |name| self.spelled(name)) }
    }

    /// What stands in an address for a name, which is not always what ink makes of it.
    fn spelled(&self, name: &str) -> String {
        name.parse::<Slug>().map_or_else(|_| name.to_owned(), |slug| slug.to_string())
    }

    /// What it calls something in front matter, the name that counts most first. Each has the name ink has for it too.
    fn names(&self, field: Field) -> &'static [&'static str];

    /// What in front matter keeps a page from readers, or from some, or ends its time, and what is said by it then. Being a draft is
    /// none of these: ink knows that in all words there are for it.
    fn hides(&self) -> &'static [Hiding] {
        &[]
    }

    /// Whether a link may be the name of a page alone, in whatever folder that is.
    fn named(&self) -> bool {
        false
    }

    /// What it makes of front matter before it is read as YAML.
    fn front<'a>(&self, text: &'a str) -> Cow<'a, str> {
        Cow::Borrowed(text)
    }

    /// What a text in front matter says, without the marks only it knows.
    fn said<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    /// What it reads as markdown and others do not.
    fn options(&self) -> Options {
        Options::empty()
    }

    /// What it reads in a text that markdown does not.
    fn marks(&self) -> &'static [Mark] {
        &[Mark::Run, Mark::Show]
    }

    /// Whether it shows a mark in code as it is typed, one that would become this elsewhere. In doubt it does not: Hexo leaves
    /// some alone, and which hangs on its version, its settings and the blanks around a fence.
    fn shows(&self, _: &Turn) -> bool {
        false
    }

    /// What such a mark becomes.
    fn turn(&self, _: Mark, inside: &str) -> Turn {
        super::liquid::read(inside)
    }

    /// Whether a file of its own language makes a feed, beyond doubt.
    fn feeds(&self, _: &str) -> bool {
        false
    }
}

/// The first of these files that is there, as all the settings.
pub fn first(tree: &Tree, names: &[&str]) -> Vec<(String, Path)> {
    let there = names.iter().filter_map(|name| name.parse().ok()).find(|path| tree.get(path).is_some());
    there.map(|path| (String::new(), path)).into_iter().collect()
}
