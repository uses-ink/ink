use std::collections::BTreeSet;

use disk::Squeeze;
use store::{Avif, Jpeg, Mean};

use super::Rule;
use crate::repo::Repo;

/// The store's keys name the encoders that are built and all they are built on, so an upgrade of any of them
/// never serves old bytes.
pub struct Encoders;

#[derive(serde::Deserialize)]
struct Lock {
    package: Vec<Package>,
}

#[derive(serde::Deserialize)]
struct Package {
    name: String,
    version: String,
    /// Each a name, with its version when several are built.
    #[serde(default)]
    dependencies: Vec<String>,
}

impl Lock {
    /// These crates and all they are built on.
    fn under<'a>(&'a self, crates: &[&'a str]) -> BTreeSet<(&'a str, &'a str)> {
        let mut found = BTreeSet::new();
        let mut pending: Vec<(&str, Option<&str>)> = crates.iter().map(|name| (*name, None)).collect();
        while let Some((name, version)) = pending.pop() {
            let named = |package: &&Package| package.name == name && version.is_none_or(|v| package.version == v);
            for package in self.package.iter().filter(named) {
                if found.insert((package.name.as_str(), package.version.as_str())) {
                    pending.extend(package.dependencies.iter().map(|on| {
                        let mut words = on.split(' ');
                        (words.next().unwrap_or_default(), words.next())
                    }));
                }
            }
        }
        found
    }
}

impl Rule for Encoders {
    const NAME: &'static str = "encoders";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let place = || "Cargo.lock".to_owned();
        let lock: Lock = match toml::from_str(repo.text("Cargo.lock")) {
            Ok(lock) => lock,
            Err(error) => return vec![(place(), error.to_string())],
        };
        let named = [
            Avif::ENCODERS,
            Jpeg::ENCODERS,
            Mean::ENCODERS,
            card::Sheet::ENCODERS,
            Squeeze::ENCODERS,
            site::Code::ENCODERS,
        ];
        named
            .into_iter()
            .filter_map(|encoders| {
                let built = store::Encoders::digest(&lock.under(encoders.crates));
                let crates = encoders.crates.join(" and ");
                let stale = built != encoders.locked;
                stale.then(|| (place(), format!("{crates} changed: the `locked` beside them in `ENCODERS` is {built}")))
            })
            .collect()
    }
}
