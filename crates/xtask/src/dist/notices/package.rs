//! What `cargo metadata` says of the crates, as far as their licences ask.

use std::path::PathBuf;

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Metadata {
    pub packages: Vec<Package>,
}

/// A crate as cargo knows it.
#[derive(Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub manifest_path: PathBuf,
    /// Where it is from; nowhere for one of ink's.
    pub source: Option<String>,
    /// The library that is not of Rust and that it brings, if any.
    pub links: Option<String>,
}

impl Package {
    /// Whether a file of its folder is one that goes along.
    pub fn brings(&self, file: &str) -> bool {
        let file = file.to_ascii_uppercase();
        file.starts_with("NOTICE") || (self.links.is_some() && file.starts_with("LICENSE"))
    }
}
