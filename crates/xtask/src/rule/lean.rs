use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::Rule;
use crate::repo::Repo;

/// What everyone waits for who builds ink stays small: how many packages there are, how many of them in two versions, and
/// how hard those are optimised that only run while building. To need more is a commit that says why, and one that needs
/// less says so too, or the next could take as many unseen.
pub struct Lean;

#[derive(Deserialize)]
struct Lock {
    package: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
}

/// The part of the workspace's manifest that says how tests are built.
#[derive(Deserialize)]
struct Manifest {
    profile: Profiles,
}

#[derive(Deserialize)]
struct Profiles {
    dev: Profile,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Profile {
    /// How macros and build scripts are built, which cargo does not optimise if nothing is said.
    build_override: Option<Level>,
    /// What is said of `*` goes before that, so it reaches them too.
    #[serde(default)]
    package: BTreeMap<String, Level>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Level {
    opt_level: Option<toml::Value>,
}

impl Lean {
    const LOCK: &str = "Cargo.lock";
    const MANIFEST: &str = "Cargo.toml";
    /// How many packages are in the lock file, ink's own among them.
    pub(super) const PACKAGES: usize = 739;
    /// How many names are there in more than one version.
    pub(super) const TWICE: usize = 44;

    fn packages(repo: &Repo) -> Result<Vec<(String, String)>, toml::de::Error> {
        let Lock { package } = toml::from_str(repo.text(Self::LOCK))?;
        let names: BTreeSet<&str> = package.iter().map(|package| package.name.as_str()).collect();
        let twice = names.iter().filter(|name| package.iter().filter(|package| package.name == **name).count() > 1);
        let counts = [
            (package.len(), Self::PACKAGES, "packages"),
            (twice.count(), Self::TWICE, "packages in more than one version"),
        ];
        let says = |(count, known, what): (usize, usize, &str)| match count.cmp(&known) {
            Ordering::Equal => None,
            Ordering::Greater => Some(format!("{count} {what}, over {known}: do without, or raise it and say why")),
            Ordering::Less => Some(format!("{count} {what}, under {known}: lower it")),
        };
        Ok(counts.into_iter().filter_map(says).map(|says| (Self::LOCK.to_owned(), says)).collect())
    }

    fn optimised(repo: &Repo) -> Result<Vec<(String, String)>, toml::de::Error> {
        let Profile { build_override, package } = toml::from_str::<Manifest>(repo.text(Self::MANIFEST))?.profile.dev;
        let every = [("build-override", build_override.as_ref()), ("package.\"*\"", package.get("*"))];
        let hard = every.into_iter().filter(|(_, level)| level.is_some_and(|level| level.opt_level.is_some()));
        let says = |name| format!("profile.dev.{name} sets opt-level, for macros and build scripts too");
        Ok(hard.map(|(name, _)| (Self::MANIFEST.to_owned(), says(name))).collect())
    }
}

impl Rule for Lean {
    const NAME: &'static str = "lean";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let read = |place: &str, found: Result<_, toml::de::Error>| {
            found.unwrap_or_else(|error| vec![(place.to_owned(), error.to_string())])
        };
        [read(Self::LOCK, Self::packages(repo)), read(Self::MANIFEST, Self::optimised(repo))].concat()
    }
}
