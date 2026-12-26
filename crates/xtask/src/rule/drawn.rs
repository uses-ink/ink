use super::Rule;
use crate::draw::Art;
use crate::repo::Repo;

/// The drawings in Rust are those the scripts draw: a script changed without `cargo xtask draw` would show nowhere, and
/// a drawing changed by hand would be lost.
pub struct Drawn;

impl Rule for Drawn {
    const NAME: &'static str = "drawn";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let old = (!Art::fresh(repo)).then(|| "not what its scripts draw: run cargo xtask draw".to_owned());
        old.into_iter().map(|old| (Art::MADE.to_owned(), old)).collect()
    }
}
