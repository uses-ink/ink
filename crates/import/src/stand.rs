use jiff::civil::Date;
use model::{Path, Place, Route, Slug, Special};
use site::Class;

/// Where a file stands in a folder of ink's.
#[derive(Debug, Clone)]
pub struct Stand {
    /// The file.
    pub to: Path,
    /// Whether its day counts, so that it is a post.
    pub dated: bool,
    /// Whether it is a draft for where it was.
    pub draft: bool,
    /// How many of its folders its old address may name; all, when nothing is said.
    pub filed: Option<usize>,
}

impl Stand {
    /// At a path.
    pub fn at(to: Path) -> Self {
        Self { to, dated: false, draft: false, filed: None }
    }

    /// The same, in a folder.
    pub fn under(self, folder: &Path) -> Self {
        Self { to: Place::At(folder.clone()).under(&self.to), ..self }
    }

    /// The same, as a post if it has a day.
    pub fn dated(self) -> Self {
        Self { dated: true, ..self }
    }

    /// The same, as a draft.
    pub fn drafted(self) -> Self {
        Self { draft: true, ..self }
    }

    /// The same, with only so many of its folders in its old address.
    pub fn filed(self, folders: usize) -> Self {
        Self { filed: Some(folders), ..self }
    }

    /// The day its name gives.
    pub fn day(&self) -> Option<Date> {
        match Class::of(&self.to) {
            Ok(Class::Writing(named)) => named.date,
            _ => None,
        }
    }

    /// The last part of its address, if it is a writing with one.
    pub fn slug(&self) -> Option<Slug> {
        match Class::of(&self.to) {
            Ok(Class::Writing(named)) => Some(named.slug),
            _ => None,
        }
    }

    /// The names of the folders it is in, as addresses have them.
    pub fn folders(&self) -> Vec<Slug> {
        self.to.parent().and_then(|folder| Slug::all(&folder).ok()).unwrap_or_default()
    }

    /// Its address on a site of ink's, if it is a page.
    pub fn route(&self) -> Option<Route> {
        let folders = self.folders();
        if Special::of(&self.to) == Some(Special::Readme) {
            return Some(Route::page(&folders));
        }
        let slug = self.slug()?;
        Some(Route::page(folders.iter().chain([&slug])))
    }
}
