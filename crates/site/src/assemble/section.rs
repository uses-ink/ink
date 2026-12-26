mod settle;

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

use model::{Diagnostic, Fate, FileId, Holder, Kind, Lang, Look, Media, Path, Problem, Report, Route, SectionId, Slug};

use super::outputs::Outputs;
use super::text::Text;
use super::writing::Pending;
use crate::settings;

/// Every section of the site: an address for every folder that holds writings. Two folders whose names make
/// one address are one section.
#[derive(Default)]
pub struct Sections {
    /// The sections, each after the one it is in.
    list: Vec<Section>,
    /// The section of each folder, or why it has none.
    folders: BTreeMap<Path, Result<SectionId, Problem>>,
}

/// One section.
pub struct Section {
    /// Where its list lives.
    pub route: Route,
    /// The slugs of its route, outermost first.
    pub slugs: Vec<Slug>,
    /// The first folder of this address.
    pub source: Path,
    /// The section it is in.
    pub parent: Option<SectionId>,
    /// Its title: from its `_ink.toml`, its readme, or its folder's name.
    pub title: String,
    /// The look its `_ink.toml` or its readme asks for, or that of the section it is in.
    pub look: Option<Look>,
    /// The language its `_ink.toml` names, or that of the section it is in.
    pub lang: Option<Lang>,
    /// The text that opens it.
    pub readme: Option<Text<FileId>>,
    settings: Option<(Path, settings::Section)>,
}

/// What the folders of a site may hold for their sections.
#[derive(Default)]
pub struct Opening {
    /// Their `_ink.toml` files, by folder.
    pub settings: BTreeMap<Path, (Path, settings::Section, Vec<Diagnostic>)>,
    /// Their readmes, by folder.
    pub readmes: BTreeMap<Path, Text>,
}

impl Sections {
    /// Makes a section for every folder that holds a writing or a readme, and for the folders above it, and
    /// gives back the writings that do not open one: a section without a readme is opened by the page of its
    /// name beside it, `about.md` for `about/`. `writings` come in the order of [`Pending::rank`].
    pub fn collect(
        opening: Opening,
        writings: Vec<Pending>,
        outputs: &mut Outputs,
        report: &mut Report,
    ) -> (Self, Vec<Pending>) {
        let mut sections = Self::default();
        let mut routes = BTreeMap::new();
        let holding = writings.iter().filter_map(|writing| writing.text.path.parent());
        for folder in Self::above(holding.chain(opening.readmes.keys().cloned())) {
            let id = sections.open(&folder, &mut routes, outputs);
            sections.folders.insert(folder, id);
        }
        sections.settle(opening, report);
        let mut rest = Vec::new();
        for writing in writings {
            let id = writing.opens().and_then(|route| routes.get(&route));
            match id.and_then(|id| sections.list.get_mut(id.0)) {
                Some(section) if section.readme.is_none() => {
                    let mut text = writing.text;
                    if let Some(spot) = text.tags.first().map(|tag| tag.spot) {
                        text.note(spot, Problem::FrontUnused { key: model::Key::Tags });
                    }
                    section.readme = Some(text.settle(Fate::Used(Kind::Section), report));
                }
                _ => rest.push(writing),
            }
        }
        sections.name();
        (sections, rest)
    }

    /// Every one of these folders and those above them, outermost first.
    fn above(folders: impl Iterator<Item = Path>) -> BTreeSet<Path> {
        let mut all = BTreeSet::new();
        for folder in folders {
            let mut at = Some(folder);
            while let Some(folder) = at.filter(|folder| !all.contains(folder)) {
                at = folder.parent();
                all.insert(folder);
            }
        }
        all
    }

    fn open(
        &mut self,
        folder: &Path,
        routes: &mut BTreeMap<Route, SectionId>,
        outputs: &mut Outputs,
    ) -> Result<SectionId, Problem> {
        let slugs = Slug::all(folder).map_err(|_| Problem::NameEmpty { name: folder.to_string() })?;
        let route = Route::page(&slugs);
        let free = match routes.entry(route.clone()) {
            Entry::Occupied(same) => return Ok(*same.get()),
            Entry::Vacant(free) => free,
        };
        outputs.take(&route, Media::Html, Holder::File(folder.clone()))?;
        let id = *free.insert(SectionId(self.list.len()));
        self.list.push(Section {
            route,
            slugs,
            source: folder.clone(),
            parent: folder.parent().and_then(|above| self.id(&above)),
            title: folder.name().to_owned(),
            look: None,
            lang: None,
            readme: None,
            settings: None,
        });
        Ok(id)
    }

    /// The section of a folder that holds a writing.
    ///
    /// # Errors
    /// Why it has none.
    pub fn find(&self, folder: &Path) -> Result<&Section, Problem> {
        let missing = || Problem::NameEmpty { name: folder.to_string() };
        let id = self.folders.get(folder).cloned().unwrap_or_else(|| Err(missing()))?;
        self.list.get(id.0).ok_or_else(missing)
    }

    /// The section of a number.
    pub fn get(&self, id: SectionId) -> Option<&Section> {
        self.list.get(id.0)
    }

    /// The number of a folder's section, if it has one.
    pub fn id(&self, folder: &Path) -> Option<SectionId> {
        self.folders.get(folder)?.as_ref().ok().copied()
    }

    /// Every section, each after the one it is in.
    pub fn iter(&self) -> impl Iterator<Item = &Section> {
        self.list.iter()
    }

    /// The route of every folder that has one.
    pub fn routes(&self) -> impl Iterator<Item = (&Path, &Route)> {
        self.folders.keys().filter_map(|folder| Some((folder, &self.find(folder).ok()?.route)))
    }

    /// The sections themselves.
    pub fn into_list(self) -> Vec<Section> {
        self.list
    }
}
