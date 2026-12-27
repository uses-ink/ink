//! Who each picture and file is for: everyone, some drafts, or nobody. One that nothing shows or links to has no
//! address.

mod audience;
mod gather;
mod home;
mod mention;
mod opened;
mod raw;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use model::{Address, Fate, Kind, Local, Media, Path, Place, Problem, Report, Site};

use url::Url;

use super::found::Sent;
use super::said::Said;
use crate::classify::Class;
use crate::css::Css;
pub use audience::{Audience, On};
pub use gather::Texts;
pub use home::{Homes, fate, held, several};
pub use mention::Mention;
pub use raw::Raw;

/// Who each picture and file of a folder is for.
pub struct Shown<'a> {
    addresses: [&'a Address; 2],
    /// Every picture and file that was sent, and who it is for.
    by: BTreeMap<&'a Path, Audience>,
    /// What else is named, which is neither: a stylesheet, say.
    others: BTreeSet<Path>,
}

impl<'a> Shown<'a> {
    /// Of these pictures and files, on the site at these addresses, none is shown yet.
    pub fn new(addresses: [&'a Address; 2], sent: impl Iterator<Item = &'a Path>) -> Self {
        let by = sent.map(|path| (path, Audience::Nobody)).collect();
        Self { addresses, by, others: BTreeSet::new() }
    }

    /// What a text shows and links to, on this page.
    pub fn read(&mut self, text: &Said, on: On<'_>) {
        for mention in &text.mentions {
            match mention {
                // A page shown as a picture shows nothing: the link stays as words, with a note.
                Mention::Path(path, shown) => {
                    if !shown || Self::picture(path) {
                        self.add(path, on);
                    }
                }
                Mention::Album(folder) => self.album(folder.as_ref(), on),
                Mention::Web(url) => self.url(url, on),
            }
        }
        // Only a picture that others can show beside a link is taken as one.
        let chosen = text.image.as_ref().and_then(|image| image.to.as_ref());
        let previews = |path: &&Path| Self::media(path).is_some_and(Media::previews);
        if let Some(path) = chosen.and_then(Self::target).filter(previews) {
            self.add(path, on);
        }
    }

    /// Every picture that lies in `folder`.
    fn album(&mut self, folder: Option<&Path>, on: On<'_>) {
        let inside = folder.map(|folder| format!("{folder}/")).unwrap_or_default();
        // What sorts between a folder and what is in it has a longer name, as `trip-old/`.
        let before = |path: &Path| !path.as_str().starts_with(&inside) && *path.as_str() < *inside;
        let from = folder.map_or(Bound::Unbounded, Bound::Excluded);
        let there = self.by.range_mut::<Path, _>((from, Bound::Unbounded)).skip_while(|(path, _)| before(path));
        let there = there.take_while(|(path, _)| path.as_str().starts_with(&inside));
        for (_, audience) in there.filter(|(path, _)| path.parent().as_ref() == folder && Self::picture(path)) {
            audience.add(on);
        }
    }

    /// What a whole address takes from the folder, when it is one of this site.
    pub fn web(&mut self, written: &str, on: On<'_>) {
        if let Some(url) = self.addresses[0].parsed(written) {
            self.url(&url, on);
        }
    }

    fn url(&mut self, url: &Url, on: On<'_>) {
        let [address, given] = self.addresses;
        if let Some(to) = address.beside(url).or_else(|| given.beside(url)) {
            self.name(&to, on);
        }
    }

    /// What the writer's style sheet, at `path`, takes from the folder.
    pub fn style(&mut self, path: &Path, css: &str) {
        for written in Css::urls(css) {
            if let Some(to) = Address::leads(self.addresses, path, &written) {
                self.name(&to, On::Everyone);
            }
        }
    }

    /// The site's icon, and each picture for the dark beside one that is shown.
    pub fn finish(mut self) -> Self {
        for name in Site::ICONS {
            if let Ok(path) = name.parse::<Path>() {
                self.add(&path, On::Everyone);
            }
        }
        let twins: Vec<_> = self.by.keys().filter_map(|dark| Some((*dark, Self::light(dark)?))).collect();
        for (dark, light) in twins {
            match self.by.get(&light).cloned() {
                Some(Audience::Everyone) => self.add(dark, On::Everyone),
                Some(Audience::Drafts(drafts)) => {
                    self.add(dark, On::Draft(None));
                    for draft in &drafts {
                        self.add(dark, On::Draft(Some(draft)));
                    }
                }
                Some(Audience::Nobody) | None => {}
            }
        }
        self
    }

    /// Whether anything shows or links to the file at `path`.
    fn has(&self, path: &Path) -> bool {
        !matches!(self.audience(path), Audience::Nobody)
    }

    /// Who the file at `path` is for.
    pub fn audience(&self, path: &Path) -> &Audience {
        self.by.get(path).unwrap_or(&Audience::Nobody)
    }

    /// Whether a page, a sheet or the settings name the file at `path`, which is no picture or file to take home.
    pub fn named(&self, path: &Path) -> bool {
        self.others.contains(path)
    }

    /// Those of `files` that have an address, each with where it goes; a line of the report says of each other one
    /// why it has none.
    pub fn split<'f>(&self, kind: Kind, files: Vec<Sent<'f>>, report: &mut Report) -> Vec<(Sent<'f>, Homes)> {
        let mut placed = Vec::new();
        for file in files {
            match self.audience(file.path) {
                Audience::Everyone => placed.push((file, vec![None])),
                Audience::Drafts(drafts) if drafts.is_empty() => {
                    report.add(file.path, Fate::Shut(kind, None), Vec::new());
                }
                Audience::Drafts(drafts) => placed.push((file, drafts.iter().cloned().map(Some).collect())),
                Audience::Nobody => {
                    report.add(file.path, Fate::Unlinked, vec![Problem::FileUnlinked.into()]);
                }
            }
        }
        placed
    }

    /// The path a link leads to, when it names one: each picture and file is at the address its path says.
    fn target(to: &Local) -> Option<&Path> {
        match to.place.as_ref()? {
            Place::Root => None,
            Place::At(path) => Some(path),
        }
    }

    fn name(&mut self, to: &Local, on: On<'_>) {
        if let Some(path) = Self::target(to) {
            self.add(path, on);
        }
    }

    /// Notes that something shows or links to `path`.
    fn add(&mut self, path: &Path, on: On<'_>) {
        if let Some(audience) = self.by.get_mut(path) {
            audience.add(on);
        } else {
            self.others.insert(path.clone());
        }
    }

    /// The picture that the one at `path` stands in for in the dark.
    fn light(path: &Path) -> Option<Path> {
        Class::light(path).filter(Self::picture)
    }

    fn media(path: &Path) -> Option<Media> {
        path.extension().and_then(|extension| Media::picture(&extension))
    }

    fn picture(path: &Path) -> bool {
        Self::media(path).is_some()
    }
}
