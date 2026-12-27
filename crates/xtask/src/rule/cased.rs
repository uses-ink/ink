use std::collections::BTreeMap;
use std::path::Path;

use super::Rule;
use crate::repo::Repo;

/// No two names differ only by their capitals: Windows and most macs keep one of them, and a checkout there fails.
pub struct Cased;

impl Rule for Cased {
    const NAME: &'static str = "cased";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let mut seen: BTreeMap<String, &Path> = BTreeMap::new();
        let mut breaches = Vec::new();
        for (place, _) in repo.ending("") {
            for path in Path::new(place).ancestors() {
                let first = *seen.entry(path.to_string_lossy().to_lowercase()).or_insert(path);
                if first == path {
                    continue;
                }
                breaches
                    .push((path.display().to_string(), format!("{} differs only by its capitals", first.display())));
                break;
            }
        }
        breaches
    }
}
