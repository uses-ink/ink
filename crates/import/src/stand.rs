use jiff::civil::Date;
use model::{Path, Place, Route, Slug, Special};
use site::Class;

use crate::front::Front;

/// Where a file stands in a folder of ink's.
#[derive(Debug, Clone)]
pub struct Stand {
    /// The file.
    pub to: Path,
    /// Its name as written where it was, which its address may be made of.
    pub name: String,
    /// Whether its day counts, so that it is a post.
    pub dated: bool,
    /// Whether it is a draft for where it was.
    pub draft: bool,
    /// How many of its folders its old address may name; all, when nothing is said.
    pub filed: Option<usize>,
    /// The collection of Jekyll it was in.
    pub among: Option<String>,
}

impl Stand {
    /// A folder with a file of this name in it is one page, and the other files are its own.
    const INDEX: &'static str = "index";

    /// At a path.
    pub fn at(to: Path) -> Self {
        Self { name: to.stem().to_owned(), to, dated: false, draft: false, filed: None, among: None }
    }

    /// Whether a file is a writing.
    pub fn markdown(path: &Path) -> bool {
        path.extension().is_some_and(|extension| Class::MARKDOWN.contains(&extension.as_str()))
    }

    /// A page, whose folder has its name when it is the index of one. What it says its address ends in is its name to ink.
    pub fn page(from: &Path, front: Option<&Front>) -> Option<Self> {
        let page = from.parent().filter(|_| from.stem() == Self::INDEX).unwrap_or_else(|| from.clone());
        if Special::of(&page).is_some() {
            return Some(Self::at(from.clone()));
        }
        // A folder has no extension, and what looks like one is a part of its name.
        let stem = if page == *from { page.stem() } else { page.name() };
        let last = front
            .and_then(|front| front.slug.as_deref())
            .and_then(|said| said.trim_matches('/').split('/').next_back());
        let slug = last.filter(|last| last.parse::<Slug>().is_ok()).unwrap_or(stem);
        Some(Self { name: stem.to_owned(), ..Self::at(page.sibling(&format!("{slug}.md"))?) })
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

    /// The same, in a collection.
    pub fn among(self, collection: &str) -> Self {
        Self { among: Some(collection.to_owned()), ..self }
    }

    /// Whether it is of this kind, by the names of Jekyll: posts, drafts, those of a collection, or pages, which are the rest.
    /// <https://jekyllrb.com/docs/configuration/front-matter-defaults/>
    pub fn is(&self, kind: &str) -> bool {
        match (kind, &self.among) {
            ("drafts", None) => self.draft,
            ("posts", None) => self.dated,
            ("pages", None) => !self.dated,
            (kind, among) => among.as_deref() == Some(kind),
        }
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

    /// The names of its folders that its old address has, spelled as they are there.
    pub fn folders(&self, spelled: impl Fn(&str) -> String) -> Vec<String> {
        self.above().take(self.filed.unwrap_or(usize::MAX)).map(spelled).collect()
    }

    /// The address of a page called `name` in its folders.
    pub fn address(&self, name: &str, spelled: impl Fn(&str) -> String) -> Option<Route> {
        let page = [self.folders(&spelled), vec![spelled(name)]].concat().join("/");
        format!("/{}/", page.trim_matches('/')).parse().ok()
    }

    /// The folders it is in.
    pub fn above(&self) -> impl Iterator<Item = &str> {
        self.to.parts().take(self.to.depth())
    }

    /// Its address on a site of ink's, if it is a page.
    pub fn route(&self) -> Option<Route> {
        let folders = self.to.parent().and_then(|folder| Slug::all(&folder).ok()).unwrap_or_default();
        if Special::of(&self.to) == Some(Special::Readme) {
            return Some(Route::page(&folders));
        }
        let slug = self.slug()?;
        Some(Route::page(folders.iter().chain([&slug])))
    }
}

/// Whether programs keep it in an address: letters, digits and what stands on them.
pub fn letter(c: char) -> bool {
    c.is_alphanumeric() || Slug::marks(c)
}
