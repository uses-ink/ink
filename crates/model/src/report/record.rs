use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use super::{Fate, Filed, Remark};
use crate::{Code, Hash, Path, Problem, Route};

/// What a build held, kept so that the next report says only what is new.
#[serde_as]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record(#[serde_as(as = "BTreeMap<DisplayFromStr, _>")] BTreeMap<Path, Seen>);

/// What a build saw of one file.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Seen {
    /// The hash of its bytes; `None` when it was refused before they were read.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub hash: Option<Hash>,
    /// The hash of what its line said: what it became and what was noted.
    #[serde_as(as = "DisplayFromStr")]
    pub told: Hash,
    /// What it became.
    pub fate: Fate,
    /// The addresses of its JPEGs that a build published: mails that are out may show them.
    #[serde_as(as = "BTreeSet<DisplayFromStr>")]
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub promised: BTreeSet<Route>,
}

impl Record {
    /// Whether a build published this address for the file at `path`.
    #[must_use]
    pub fn promised(&self, path: &Path, route: &Route) -> bool {
        self.0.get(path).is_some_and(|seen| seen.promised.contains(route))
    }

    /// Notes the addresses this build published, beside those `before` had for the files that are still there: one
    /// left out of a build, as its post was gone or it was not made yet, is in the mails all the same.
    pub fn promise<'a>(&mut self, before: Option<&Record>, published: impl IntoIterator<Item = (&'a Path, &'a Route)>) {
        for (path, seen) in &mut self.0 {
            if let Some(before) = before.and_then(|before| before.0.get(path)) {
                seen.promised.extend(before.promised.iter().cloned());
            }
        }
        for (path, route) in published {
            if let Some(seen) = self.0.get_mut(path) {
                seen.promised.insert(route.clone());
            }
        }
    }

    /// What each file that was meant to be sent became, for one who is told that a later build was refused and left the
    /// site as it was. Its notes are not kept.
    pub(super) fn filed(&self) -> impl Iterator<Item = Filed> {
        let sent = self.0.iter().filter(|(_, seen)| !matches!(seen.fate, Fate::Hidden | Fate::Removed));
        sent.map(|(path, seen)| {
            // That a file holds a key is all there is to say of it, and is not to be lost.
            let key = matches!(seen.fate, Fate::Skipped(Code::FileKey)).then(|| Remark::of(&Problem::FileKey.into()));
            Filed { name: path.as_str().to_owned(), fate: seen.fate.clone(), notes: key.into_iter().collect(), more: 0 }
        })
    }

    /// The files it is about.
    pub(super) fn paths(&self) -> impl Iterator<Item = &Path> {
        self.0.keys()
    }

    pub(super) fn get(&self, path: &Path) -> Option<&Seen> {
        self.0.get(path)
    }
}

impl FromIterator<(Path, Seen)> for Record {
    fn from_iter<T: IntoIterator<Item = (Path, Seen)>>(files: T) -> Self {
        Self(files.into_iter().collect())
    }
}
