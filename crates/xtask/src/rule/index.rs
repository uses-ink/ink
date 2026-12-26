use std::path::Path;

use super::Rule;
use crate::repo::Repo;

/// The `README.md` of every folder of docs names each file and folder in it, so nothing written is lost.
pub struct Index;

impl Index {
    const README: &str = "README.md";
}

impl Rule for Index {
    const NAME: &'static str = "index";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let mut breaches = Vec::new();
        for (place, _) in repo.ending(".md").filter(|(place, _)| place.starts_with("docs/")) {
            // A folder is named by the one above it, through its own README.
            let file = Path::new(place);
            let named = if file.ends_with(Self::README) { file.parent().unwrap_or(file) } else { file };
            let (Some(folder), Some(name)) = (named.parent(), named.file_name()) else { continue };
            if named == Path::new("docs") {
                continue;
            }
            let index = folder.join(Self::README);
            let within = |letter: char| letter.is_alphanumeric() || matches!(letter, '.' | '-' | '_');
            let mut words = repo.text(&index.to_string_lossy()).split(|letter| !within(letter));
            if !words.any(|word| *word == *name) {
                breaches.push((index.to_string_lossy().into_owned(), format!("{} is missing", named.display())));
            }
        }
        breaches
    }
}
