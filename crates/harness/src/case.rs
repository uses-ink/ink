mod files;
mod plan;
mod same;

use std::sync::Arc;

use camino::{Utf8Path, Utf8PathBuf};
use disk::Folder;
use site::{Build, Built, Cache, Scan};

pub use plan::Plan;
use same::Same;

use crate::law::{Folder as Sent, Law, Laws, View};
use crate::outcome::{Outcome, Refusal};

/// A folder to build: written to a temporary directory, read by the same reader `ink` uses, built, and
/// checked against a set of [`Law`]s, the standard [`Laws`] unless [`Case::laws`] says otherwise. Edit it
/// after a build with [`Outcome::then`] to test rebuilds.
#[derive(Debug, Clone)]
pub struct Case<L: Law = Laws> {
    name: String,
    dir: Arc<tempfile::TempDir>,
    plan: Plan,
    cache: Cache,
    laws: L,
}

impl Case {
    /// An empty folder, named for failure messages and snapshots.
    ///
    /// # Panics
    /// When no temporary directory can be made.
    #[must_use]
    pub fn new(name: &str) -> Self {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("case {name}: no temporary directory: {e}"));
        Self {
            name: name.to_owned(),
            dir: Arc::new(dir),
            plan: Plan::default(),
            cache: Cache::default().lasting(),
            laws: Laws::default(),
        }
    }

    /// A copy of a folder of `crates/harness/fixtures`.
    #[must_use]
    pub fn fixture(name: &str) -> Self {
        let root = Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(name);
        let case = Self::new(name);
        case.copy(&root, &root);
        case
    }
}

impl<L: Law> Case<L> {
    /// The same case under another name, for the stages of a script.
    #[must_use]
    pub fn renamed(mut self, name: &str) -> Self {
        name.clone_into(&mut self.name);
        self
    }

    /// The host it is built for.
    #[must_use]
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The case's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where the folder is, to hand to `ink` itself.
    ///
    /// # Panics
    /// When the temporary directory has no UTF-8 path.
    #[must_use]
    pub fn root(&self) -> Utf8PathBuf {
        Utf8PathBuf::from_path_buf(self.dir.path().to_owned())
            .unwrap_or_else(|p| panic!("{} is not UTF-8", p.display()))
    }

    /// Changes the host the case is built for.
    #[must_use]
    pub fn host(mut self, change: impl FnOnce(&mut Plan)) -> Self {
        change(&mut self.plan);
        self
    }

    /// The same case, checked against another set of laws; `()` checks none.
    #[must_use]
    pub fn laws<M: Law>(self, laws: M) -> Case<M> {
        Case { name: self.name, dir: self.dir, plan: self.plan, cache: self.cache, laws }
    }

    /// Builds the folder, then checks every law. Unless the laws are `()`, it also builds twice more, from
    /// nothing and again through the cache this build filled, and all three must agree.
    ///
    /// # Panics
    /// When the build fails or a law is broken; the message says which and shows the report.
    #[must_use]
    pub fn build(self) -> Outcome<L> {
        let name = self.name.clone();
        self.settle().unwrap_or_else(|refusal| panic!("case {name}: the build failed\n{refusal}"))
    }

    /// As [`Case::build`], for a folder that may be one ink refuses.
    ///
    /// # Errors
    /// Why the build was refused.
    ///
    /// # Panics
    /// When a law is broken.
    pub fn settle(mut self) -> Result<Outcome<L>, Refusal> {
        let mut cache = self.cache.clone();
        let built = self.attempt(&mut cache)?;
        self.cache = cache;
        let outcome = Outcome::new(self, built);
        let case = outcome.case();
        let view =
            View::new(&outcome.built().artifacts, &outcome.built().report).of(Sent::read(&case.root()).map(|folder| {
                let plan = &case.plan;
                folder.at([Some(plan.address.as_str()), plan.given.as_deref()].into_iter().flatten())
            }));
        let mut breaches = case.laws.breaches(&view);
        if case.laws.rebuilds() {
            let fresh = case.attempt(&mut Cache::default());
            let made = case.cache.shelf().made();
            let warm = case.attempt(&mut case.cache.clone());
            breaches.extend(Same::check(outcome.built(), fresh, "a build from nothing"));
            breaches.extend(Same::check(outcome.built(), warm, "a rebuild through the cache"));
            breaches.extend(Same::idle(made, case.cache.shelf().made()));
            breaches.extend(Same::turned(case, outcome.built()));
        }
        if !breaches.is_empty() {
            let list: Vec<String> = breaches.iter().map(ToString::to_string).collect();
            panic!("case {}: {} law(s) broken\n{}\n\n{}", case.name, list.len(), list.join("\n"), outcome.report());
        }
        Ok(outcome)
    }

    /// Builds the folder and expects it to fail.
    ///
    /// # Panics
    /// When it builds.
    #[must_use]
    pub fn fails(self) -> Refusal {
        match self.attempt(&mut self.cache.clone()) {
            Ok(built) => panic!("case {}: expected the build to fail, it built\n{}", self.name, built.report),
            Err(refusal) => refusal,
        }
    }

    fn attempt(&self, cache: &mut Cache) -> Result<Built, Refusal> {
        self.attempt_at(&self.root(), cache)
    }

    /// Builds the folder at `root` for the host of this case.
    fn attempt_at(&self, root: &Utf8Path, cache: &mut Cache) -> Result<Built, Refusal> {
        let host = self.plan.host();
        let tree = Folder::new(root.to_owned()).read(Scan::new(self.plan.limits)).map_err(|e| Refusal::of(&e))?;
        Build::new(host).run(&tree, cache).map_err(|e| Refusal::of(&e))
    }
}
