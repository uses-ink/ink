use camino::Utf8Path;
use model::{Diagnostic, Problem, Report, Still};
use site::{Built, Cache};

use super::Case;
use crate::law::{Breach, Law, View};
use crate::outcome::Refusal;

/// Builds of one folder agree, whatever the cache held. It compares two builds, so a case checks it itself
/// and it finds nothing in one.
pub struct Same;

impl Law for Same {
    const NAME: &'static str = "same";

    fn breaches(&self, _view: &View<'_>) -> Vec<Breach> {
        Vec::new()
    }
}

impl Same {
    /// Where `other`, built by `how`, differs from `ours`: in a file, or in what the report says of one.
    pub fn check(ours: &Built, other: Result<Built, Refusal>, how: &str) -> Vec<Breach> {
        let other = match other {
            Ok(built) => built,
            Err(refusal) => return vec![Breach::of::<Self>("", format!("{how} fails: {refusal}"))],
        };
        let (a, b) = (&ours.artifacts, &other.artifacts);
        let changed = a.iter().filter(|(route, artifact)| b.get(route) != Some(*artifact)).map(|(route, _)| route);
        let extra = b.iter().filter(|(route, _)| a.get(route).is_none()).map(|(route, _)| route);
        let mut breaches: Vec<Breach> = changed
            .chain(extra)
            .map(|route| Breach::of::<Self>(route.as_str(), format!("{how} serves something else")))
            .collect();
        if Self::verdicts(&ours.report) != Self::verdicts(&other.report) {
            breaches.push(Breach::of::<Self>("the report", format!("{how} reports\n{}", other.report)));
        }
        breaches
    }

    /// Where a build through the cache that just built the folder differs from one from nothing, once every page of it
    /// is gone and no picture or file is, and again once the pages are back: what a page showed must come and go with it.
    pub(super) fn turned<L: Law>(case: &Case<L>, ours: &Built) -> Vec<Breach> {
        let Some(bare) = case.bare() else { return Vec::new() };
        let Some(root) = Utf8Path::from_path(bare.path()) else { return Vec::new() };
        let mut warm = case.cache.clone();
        let without = case.attempt_at(root, &mut warm);
        let mut breaches = match without {
            Ok(without) => Self::check(
                &without,
                case.attempt_at(root, &mut Cache::default()),
                "a build from nothing without its pages",
            ),
            // A folder that cannot be built without its pages has no such site.
            Err(_) => return Vec::new(),
        };
        breaches.extend(Self::check(ours, case.attempt(&mut warm), "a rebuild once its pages are back"));
        breaches
    }

    /// Whether a rebuild of the same folder made anything again, from how much was made before and after it.
    pub fn idle(before: u64, after: u64) -> Option<Breach> {
        let again = after - before;
        (again > 0).then(|| Breach::of::<Self>("the store", format!("a rebuild makes {again} objects again")))
    }

    /// What a report says of each file, less how it changed and what was removed: those depend on the
    /// build before.
    fn verdicts(report: &Report) -> Vec<String> {
        let kept = report.files().iter().filter(|f| f.fate != model::Fate::Removed);
        // That a file was on the site at the build before is as much of that build as that one is gone: its note is
        // read as the one a first build has, or as none where that has none, and nothing else is passed over.
        let read = |note: &Diagnostic| match note.problem {
            Problem::FileGone(_, Still::Unlinked) => Some(Problem::FileUnlinked.into()),
            Problem::FileGone(_, Still::Draft) => None,
            _ => Some(note.clone()),
        };
        kept.map(|f| format!("{} {:?} {:?}", f.name, f.fate, f.diagnostics.iter().filter_map(read).collect::<Vec<_>>()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Same;
    use crate::Case;

    #[test]
    fn two_builds_that_differ_are_told_apart() {
        let built = |text: &str| Case::new("same").file("a.md", text).build().built;
        let ours = built("# A\n\nOne.\n");
        assert_eq!(Same::check(&ours, Ok(built("# A\n\nOne.\n")), "again"), []);
        let places = |text: &str| -> Vec<String> {
            Same::check(&ours, Ok(built(text)), "again").into_iter().map(|breach| breach.place).collect()
        };
        assert_eq!(places("# A\n\nTwo.\n"), ["/a/"]);
        assert_eq!(places("# A\n\nOne.\n\n[^b]: B\n"), ["the report"]);
        // The same pages, and a note at another column.
        let at = |text: &str| built(text).report;
        assert_ne!(Same::verdicts(&at("[a](gone.md)\n")), Same::verdicts(&at("  [a](gone.md)\n")));
        let refused = Case::new("same").file("_ink.toml", "=").fails();
        assert_eq!(Same::check(&ours, Err(refused), "again").len(), 1);
    }

    #[test]
    fn a_rebuild_that_makes_something_again_is_found() {
        assert_eq!(Same::idle(3, 3), None);
        assert!(Same::idle(3, 4).is_some());
    }
}
