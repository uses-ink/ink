mod cased;
mod codes;
mod drawn;
mod encoders;
mod index;
mod layers;
mod lean;
mod length;
mod linked;
mod listed;
mod longhand;
mod names;
mod needed;
mod orphan;
mod program;
mod prose;
mod scale;
mod sheet;
#[cfg(test)]
mod tests;
mod told;
mod tried;

use std::fmt;

#[cfg(test)]
pub use needed::Needed;

use crate::repo::Repo;

/// A rule about the repository's text that neither the compiler nor clippy checks. Each has a test that
/// breaks it.
pub trait Rule {
    /// Its name, printed with each breach.
    const NAME: &'static str;

    /// Every place that breaks it, and how.
    fn breaches(repo: &Repo) -> Vec<(String, String)>;
}

/// One place a rule is broken.
#[derive(Debug, PartialEq, Eq)]
pub struct Breach {
    rule: &'static str,
    place: String,
    says: String,
}

impl Breach {
    fn of<R: Rule>(repo: &Repo) -> impl Iterator<Item = Self> {
        R::breaches(repo).into_iter().map(|(place, says)| Self { rule: R::NAME, place, says })
    }
}

impl fmt::Display for Breach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}: {}", self.rule, self.place, self.says)
    }
}

/// Every breach of every rule.
pub fn all(repo: &Repo) -> Vec<Breach> {
    Breach::of::<length::Length>(repo)
        .chain(Breach::of::<cased::Cased>(repo))
        .chain(Breach::of::<codes::Codes>(repo))
        .chain(Breach::of::<drawn::Drawn>(repo))
        .chain(Breach::of::<encoders::Encoders>(repo))
        .chain(Breach::of::<orphan::Orphan>(repo))
        .chain(Breach::of::<layers::Layers>(repo))
        .chain(Breach::of::<lean::Lean>(repo))
        .chain(Breach::of::<index::Index>(repo))
        .chain(Breach::of::<listed::Listed>(repo))
        .chain(Breach::of::<linked::Linked>(repo))
        .chain(Breach::of::<longhand::Longhand>(repo))
        .chain(Breach::of::<needed::Needed>(repo))
        .chain(Breach::of::<told::Told>(repo))
        .chain(Breach::of::<names::Names>(repo))
        .chain(Breach::of::<program::Program>(repo))
        .chain(Breach::of::<prose::Prose>(repo))
        .chain(Breach::of::<scale::Scale>(repo))
        .chain(Breach::of::<tried::Tried>(repo))
        .collect()
}
