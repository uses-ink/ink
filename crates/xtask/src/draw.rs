mod piece;

use std::collections::BTreeMap;
use std::io::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

use model::Hash;
use serde::{Deserialize, Serialize};

use crate::repo::Repo;
use crate::tool::Tool;
use piece::Piece;

/// The drawings of ink's own pages, made from the scripts in `crates/home/art`.
pub struct Art {
    sources: PathBuf,
    made: PathBuf,
}

/// The files made, and what they were made from.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stamp {
    sources: String,
    made: String,
}

impl Art {
    /// The files made, by the crate that reads them.
    pub const MADE: &str = "crates/home/src/generated";
    const SOURCES: &str = "crates/home/art/";
    const STAMP: &str = "stamp.toml";

    /// The drawings of the repository at `root`.
    pub fn of(root: &Path) -> Self {
        Self { sources: root.join(Self::SOURCES), made: root.join(Self::MADE) }
    }

    /// Draws every piece into Rust and bundles the script that moves the little guy.
    pub fn draw(&self, repo: &Repo) -> Result<()> {
        // Whatever is installed there is what the lockfile says, or this fails.
        self.run(Command::new("pnpm").args(["install", "--frozen-lockfile"]))?;
        let pieces: BTreeMap<String, Piece> = serde_json::from_slice(&self.run(Command::new("node").arg("piece.js"))?)?;
        std::fs::create_dir_all(&self.made)?;
        let drawings = Piece::source(&pieces)?;
        std::fs::write(self.made.join("drawing.rs"), &drawings)?;
        let bundle = ["exec", "esbuild", "page.js", "--bundle", "--minify", "--format=iife", "--target=es2022"];
        let script = self.run(Command::new("pnpm").args(bundle))?;
        std::fs::write(self.made.join("page.js"), &script)?;
        let made = Self::hash([("drawing.rs", drawings.as_bytes()), ("page.js", &script)]);
        let stamp = toml::to_string(&Stamp { sources: Self::sources(repo), made }).map_err(Error::other)?;
        std::fs::write(self.made.join(Self::STAMP), stamp)
    }

    /// What the stamp must say of the files in `repo`.
    fn stamp(repo: &Repo) -> Stamp {
        let made =
            ["drawing.rs", "page.js"].map(|name| (name, repo.text(&format!("{}/{name}", Self::MADE)).as_bytes()));
        Stamp { sources: Self::sources(repo), made: Self::hash(made) }
    }

    /// The hash of all the drawings are made from.
    fn sources(repo: &Repo) -> String {
        let files = [".js", ".json", ".yaml"].iter().flat_map(|end| repo.ending(end));
        let files: BTreeMap<_, _> = files.filter(|(name, _)| name.starts_with(Self::SOURCES)).collect();
        Self::hash(files.into_iter().map(|(name, text)| (name, text.as_bytes())))
    }

    /// One hash for all of these, by name.
    fn hash<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> String {
        let each = files.into_iter().flat_map(|(name, bytes)| [Hash::of(name.as_bytes()), Hash::of(bytes)]);
        Hash::of(each.map(|hash| hash.to_string()).collect::<String>().as_bytes()).to_string()
    }

    /// Whether the files made are those the sources make now, as they were made.
    pub fn fresh(repo: &Repo) -> bool {
        let said = repo.text(&format!("{}/{}", Self::MADE, Self::STAMP));
        toml::from_str::<Stamp>(said).is_ok_and(|stamp| stamp == Self::stamp(repo))
    }

    /// A stamp for the files in `repo`, for tests.
    #[cfg(test)]
    pub fn stamped(repo: &Repo) -> String {
        toml::to_string(&Self::stamp(repo)).unwrap()
    }

    fn run(&self, command: &mut Command) -> Result<Vec<u8>> {
        Tool(command.current_dir(&self.sources)).said()
    }
}
