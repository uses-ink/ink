use std::path::Path;

use super::Rule;
use crate::repo::Repo;

/// Every source file is a module of the one above it. The compiler never looks at a file nobody names, so its
/// tests would stop running and nothing would say so.
pub struct Orphan;

impl Orphan {
    /// Whether the file `name` is named by the file that should hold it; a crate's own root needs none.
    fn held(repo: &Repo, name: &str) -> bool {
        let file = Path::new(name);
        let (Some(folder), Some(stem)) = (file.parent(), file.file_stem().and_then(|stem| stem.to_str())) else {
            return true;
        };
        if matches!(stem, "lib" | "main") {
            return true;
        }
        let above = [folder.join("lib.rs"), folder.join("main.rs"), folder.with_extension("rs")];
        above.iter().any(|above| repo.source(&above.to_string_lossy()).is_some_and(|file| Self::names(file, stem)))
    }

    /// Whether a file is a part of something: all in `src` is, and what is in a folder of `tests`; a file right in
    /// `tests` is a program of its own.
    fn part(name: &str) -> bool {
        let deep = name.split_once("/tests/").is_some_and(|(_, rest)| rest.contains('/'));
        name.contains("/src/") || deep
    }

    /// Whether a source has `mod stem;`.
    fn names(source: &syn::File, stem: &str) -> bool {
        source
            .items
            .iter()
            .any(|item| matches!(item, syn::Item::Mod(held) if held.content.is_none() && held.ident == stem))
    }
}

impl Rule for Orphan {
    const NAME: &'static str = "orphan";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let sources = repo.ending(".rs").map(|(name, _)| name).filter(|name| Self::part(name));
        let lost = sources.filter(|name| !Self::held(repo, name));
        lost.map(|name| (name.to_owned(), "no module names it, so it is never compiled".to_owned())).collect()
    }
}
