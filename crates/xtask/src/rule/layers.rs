use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::Rule;
use crate::repo::Repo;

/// A crate uses only those of the others that `layers.toml` lets it, so what is pure stays apart from the disk and
/// the network.
pub struct Layers;

/// What a crate is built on. Tests may use what they like.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Needs {
    #[serde(default)]
    dependencies: BTreeMap<String, toml::Value>,
    #[serde(default)]
    build_dependencies: BTreeMap<String, toml::Value>,
}

/// The part of a crate's manifest that says so: for every system, and for some.
#[derive(Deserialize)]
struct Manifest {
    #[serde(flatten)]
    all: Needs,
    #[serde(default)]
    target: BTreeMap<String, Needs>,
}

impl Manifest {
    fn used(&self) -> impl Iterator<Item = &String> {
        let needs = std::iter::once(&self.all).chain(self.target.values());
        needs.flat_map(|needs| needs.dependencies.keys().chain(needs.build_dependencies.keys()))
    }
}

impl Layers {
    const TABLE: &str = "crates/xtask/layers.toml";
    /// What every package of ink is called, before its own name.
    const OURS: &str = "ink-";

    fn unlisted(repo: &Repo) -> Result<Vec<(String, String)>, toml::de::Error> {
        let table: BTreeMap<String, BTreeSet<String>> = toml::from_str(repo.text(Self::TABLE))?;
        let mut breaches = Vec::new();
        for (place, text) in repo.ending("/Cargo.toml") {
            let Some(name) = place.strip_prefix("crates/").and_then(|rest| rest.strip_suffix("/Cargo.toml")) else {
                continue;
            };
            let Some(allowed) = table.get(name) else {
                breaches.push((Self::TABLE.to_owned(), format!("{name} is missing")));
                continue;
            };
            let used = toml::from_str::<Manifest>(text)?;
            let used = used.used().map(|key| key.strip_prefix(Self::OURS).unwrap_or(key));
            let over = used.filter(|name| table.contains_key(*name) && !allowed.contains(*name));
            breaches.extend(over.map(|other| (place.to_owned(), format!("{name} may not use {other}"))));
        }
        Ok(breaches)
    }
}

impl Rule for Layers {
    const NAME: &'static str = "layers";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        Self::unlisted(repo).unwrap_or_else(|error| vec![(Self::TABLE.to_owned(), error.to_string())])
    }
}
