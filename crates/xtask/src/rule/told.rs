use model::{Key, Look};
use strum::VariantArray as _;

use super::Rule;
use crate::repo::Repo;

/// The pages that tell writers what they may set name all of it.
pub struct Told;

impl Told {
    const WRITING: &str = "crates/home/words/docs/write/lines.md";
    const SETTINGS: &str = "crates/home/words/docs/site/settings.md";
    const LOOKS: &str = "crates/home/words/docs/site/looks.md";

    /// Each page with all it is to name, in backticks.
    fn pages() -> [(&'static str, Vec<String>); 3] {
        let keys = |keys: &[Key]| keys.iter().map(ToString::to_string).collect::<Vec<_>>();
        [
            (Self::WRITING, keys(Key::WRITING)),
            (Self::SETTINGS, keys(Key::SITE)),
            (Self::LOOKS, Look::VARIANTS.iter().map(ToString::to_string).collect()),
        ]
    }
}

impl Rule for Told {
    const NAME: &'static str = "told";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let pages = Self::pages().into_iter().flat_map(|(page, names)| names.into_iter().map(move |name| (page, name)));
        let untold = pages.filter(|(page, name)| !repo.text(page).contains(&format!("`{name}`")));
        untold.map(|(page, name)| (page.to_owned(), format!("{name} is missing"))).collect()
    }
}
