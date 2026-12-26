mod context;
mod feed;
mod file;
mod page;
mod refusal;
mod sitemap;
mod snapshot;

use model::{Artifact, Fate, Media, Report};
use site::Built;

pub use feed::Item;
pub use file::FileCheck;
pub use page::{Found, PageCheck};
pub use refusal::Refusal;

use crate::case::Case;
use crate::law::{Law, Laws};
pub(crate) use context::Context;

/// A built case: its files, its report, and the case to edit for the next build.
#[derive(Debug)]
pub struct Outcome<L: Law = Laws> {
    case: Case<L>,
    pub(crate) built: Built,
}

impl<L: Law> Outcome<L> {
    pub(crate) fn new(case: Case<L>, built: Built) -> Self {
        Self { case, built }
    }

    /// The case as it was built.
    #[must_use]
    pub fn case(&self) -> &Case<L> {
        &self.case
    }

    /// The case, to edit and build again; the cache carries over, as it does in `ink serve`.
    #[must_use]
    pub fn then(self) -> Case<L> {
        self.case
    }

    fn context(&self) -> Context<'_> {
        Context { name: self.case.name(), report: &self.built.report }
    }

    /// What the build made.
    #[must_use]
    pub fn built(&self) -> &Built {
        &self.built
    }

    /// The report as the server sends it.
    #[must_use]
    pub fn report(&self) -> String {
        self.built.report.to_string()
    }

    /// The report itself.
    #[must_use]
    pub fn lines(&self) -> &Report {
        &self.built.report
    }

    /// The report line of a file, to check its fate and notes.
    ///
    /// # Panics
    /// When the report has no line for it.
    #[must_use]
    #[track_caller]
    pub fn file(&self, name: &str) -> FileCheck<'_> {
        match self.built.report.find(name) {
            Some(file) => FileCheck::new(self.context(), file),
            None => panic!("case {}: the report has no line for {name}\n{}", self.case.name(), self.report()),
        }
    }

    /// The page at a route, parsed, to check by CSS selector.
    ///
    /// # Panics
    /// When the site holds no HTML there.
    #[must_use]
    #[track_caller]
    pub fn page(&self, route: &str) -> PageCheck<'_> {
        match self.artifact(route) {
            Some(artifact) if artifact.media == Media::Html => PageCheck::new(self.context(), route, &artifact.bytes),
            Some(artifact) => panic!("case {}: {route} is {}, not a page", self.case.name(), artifact.media),
            None => panic!("case {}: no page at {route}\nroutes:\n{}", self.case.name(), self.routes().join("\n")),
        }
    }

    /// The file at a route, if the site holds one.
    #[must_use]
    pub fn artifact(&self, route: &str) -> Option<&Artifact> {
        self.built.artifacts.iter().find(|(r, _)| r.as_str() == route).map(|(_, artifact)| artifact)
    }

    /// The file at a route.
    ///
    /// # Panics
    /// When the site holds none.
    #[must_use]
    #[track_caller]
    pub fn served(&self, route: &str) -> &Artifact {
        self.artifact(route).unwrap_or_else(|| {
            panic!("case {}: no file at {route}\nroutes:\n{}", self.case.name(), self.routes().join("\n"))
        })
    }

    /// Asserts the site holds a file of this kind at a route.
    ///
    /// # Panics
    /// When it does not.
    #[track_caller]
    pub fn holds(&self, route: &str, media: Media) {
        let found = self.served(route).media;
        assert!(found == media, "case {}: {route} is {found}, not {media}", self.case.name());
    }

    /// Asserts the site holds nothing at a route.
    ///
    /// # Panics
    /// When it does.
    #[track_caller]
    pub fn lacks(&self, route: &str) {
        if let Some(artifact) = self.artifact(route) {
            panic!("case {}: expected nothing at {route}, found {}", self.case.name(), artifact.media);
        }
    }

    /// Every route with its media type, one per line.
    #[must_use]
    pub fn routes(&self) -> Vec<String> {
        self.built.artifacts.iter().map(|(route, a)| format!("{route} {}", a.media)).collect()
    }

    /// The feed's items, in order.
    ///
    /// # Panics
    /// When the site has no feed.
    #[must_use]
    #[track_caller]
    pub fn feed(&self) -> Vec<Item> {
        Item::all(&String::from_utf8_lossy(&self.served("/feed.xml").bytes))
    }

    /// The file at a route as text, if the site holds one.
    #[must_use]
    pub fn text(&self, route: &str) -> Option<String> {
        self.artifact(route).map(|a| String::from_utf8_lossy(&a.bytes).into_owned())
    }

    /// Where each root setting came from.
    #[must_use]
    pub fn origins(&self) -> &model::Origins {
        &self.built.origins
    }

    /// The titles in the header menu, in order, as the page for addresses that lead nowhere has it: the home page may
    /// list them itself.
    #[must_use]
    pub fn menu(&self) -> Vec<String> {
        self.page("/404.html").all("header nav a")
    }

    /// Whether the report puts any file at this fate.
    #[must_use]
    pub fn any(&self, fate: &Fate) -> bool {
        self.built.report.files().iter().any(|f| &f.fate == fate)
    }

    /// Asserts `found` equals `wanted`, showing both as a diff and the report beside them.
    ///
    /// # Panics
    /// When they differ.
    #[track_caller]
    pub fn expect<T: std::fmt::Debug + PartialEq>(&self, what: &str, found: &T, wanted: &T) {
        if let Some(diff) = Context::differ(found, wanted) {
            panic!("case {}: {what}\n{diff}\n\nreport:\n{}", self.case.name(), self.report());
        }
    }
}
