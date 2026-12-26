use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The text files the rules read, by path from the root of the repository.
#[derive(Default)]
pub struct Repo {
    /// Where it is; nowhere, for one that a test made up.
    root: Option<PathBuf>,
    files: BTreeMap<String, Kept>,
}

/// A file, and what it says as Rust: many rules ask, and it is read as that once.
struct Kept {
    text: String,
    source: OnceCell<syn::Result<syn::File>>,
}

impl From<String> for Kept {
    fn from(text: String) -> Self {
        Self { text, source: OnceCell::new() }
    }
}

impl Kept {
    fn source(&self) -> &syn::Result<syn::File> {
        self.source.get_or_init(|| syn::parse_file(&self.text))
    }
}

impl Repo {
    /// Where ink's own text lives.
    const PLACES: &[&str] = &[
        ".github",
        "crates",
        "deploy",
        "docs",
        "fuzz",
        "CHANGELOG.md",
        "CONTRIBUTING.md",
        "Cargo.lock",
        "Cargo.toml",
        "NOTICE.md",
        "README.md",
        "SECURITY.md",
    ];

    /// Where the tools of the drawings are installed, and where cargo builds: a target run by hand leaves one in `fuzz/`.
    const STRANGERS: [&'static str; 2] = ["node_modules", "target"];

    /// Reads the text files under `root`.
    pub fn read(root: &Path) -> std::io::Result<Self> {
        let mut files = BTreeMap::new();
        for place in Self::PLACES {
            let own =
                |entry: &walkdir::DirEntry| !Self::STRANGERS.iter().any(|stranger| entry.file_name() == *stranger);
            for entry in walkdir::WalkDir::new(root.join(place)).into_iter().filter_entry(own) {
                let entry = entry?;
                let known = entry.path().extension().is_some_and(|end| {
                    ["rs", "md", "lock", "case", "snap", "toml", "js", "json", "yaml", "yml"].iter().any(|e| end == *e)
                });
                if known && entry.file_type().is_file() {
                    let name = entry.path().strip_prefix(root).unwrap_or(entry.path()).to_string_lossy().into_owned();
                    files.insert(name, std::fs::read_to_string(entry.path())?.into());
                }
            }
        }
        Ok(Self { root: Some(root.to_owned()), files })
    }

    /// A repository of these files, for tests.
    #[cfg(test)]
    pub fn of(files: &[(&str, &str)]) -> Self {
        let files = files.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned().into())).collect();
        Self { root: None, files }
    }

    /// Files whose names end so.
    pub fn ending(&self, end: &str) -> impl Iterator<Item = (&str, &str)> {
        self.files
            .iter()
            .filter(move |(name, _)| name.ends_with(end))
            .map(|(name, kept)| (name.as_str(), kept.text.as_str()))
    }

    /// Whether a file or a folder is there, read or not.
    pub fn has(&self, name: &str) -> bool {
        self.files.contains_key(name) || self.root.as_ref().is_some_and(|root| root.join(name).exists())
    }

    /// One file's text; empty when it is not there, which breaks whatever rule needs it.
    pub fn text(&self, name: &str) -> &str {
        self.files.get(name).map_or("", |kept| &kept.text)
    }

    /// Every source, as Rust or as why it is none.
    pub fn sources(&self) -> impl Iterator<Item = (&str, &syn::Result<syn::File>)> {
        let rust = |name: &str| Path::new(name).extension().is_some_and(|end| end == "rs");
        self.files.iter().filter(move |(name, _)| rust(name)).map(|(name, kept)| (name.as_str(), kept.source()))
    }

    /// One of them, if it is there and is Rust.
    pub fn source(&self, name: &str) -> Option<&syn::File> {
        self.files.get(name)?.source().as_ref().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::Repo;

    #[test]
    fn what_was_built_or_fetched_is_not_read_as_inks_own() {
        let temp = tempfile::tempdir().unwrap();
        for name in ["fuzz/kept.rs", "fuzz/target/release/out.rs", "docs/node_modules/a.md"] {
            let at = temp.path().join(name);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, "x").unwrap();
        }
        for place in Repo::PLACES {
            if !temp.path().join(place).exists() {
                std::fs::write(temp.path().join(place), "").unwrap();
            }
        }
        let repo = Repo::read(temp.path()).unwrap();
        assert_eq!(repo.ending(".rs").map(|(name, _)| name).collect::<Vec<_>>(), ["fuzz/kept.rs"]);
        assert!(repo.ending("a.md").next().is_none());
    }
}
