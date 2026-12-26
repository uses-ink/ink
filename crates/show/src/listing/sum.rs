use std::collections::BTreeMap;

use model::{Change, Fate, FileReport, Kind, Severity};

use crate::screen::Screen;
use crate::style::Tone;

/// How many of each thing a report tells of.
#[derive(Debug, Default)]
pub struct Sum {
    published: BTreeMap<Kind, usize>,
    used: usize,
    new: usize,
    changed: usize,
    draft: usize,
    ahead: usize,
    skipped: usize,
    private: usize,
    hidden: usize,
    removed: usize,
    warnings: usize,
    notes: usize,
    same: usize,
}

impl Sum {
    /// Counts the files with news; `same` have none.
    pub fn of<'a>(news: impl IntoIterator<Item = &'a FileReport>, same: usize) -> Self {
        let mut sum = Self { same, ..Self::default() };
        for file in news {
            if matches!(file.fate, Fate::Published(..) | Fate::Used(_)) {
                match file.change {
                    Change::New => sum.new += 1,
                    Change::Changed => sum.changed += 1,
                    Change::Same | Change::Removed => sum.same += 1,
                }
            }
            match &file.fate {
                Fate::Published(kind, _) => *sum.published.entry(*kind).or_default() += 1,
                Fate::Draft(_) => sum.draft += 1,
                Fate::Ahead(_) => sum.ahead += 1,
                Fate::Skipped(_) => sum.skipped += 1,
                Fate::Private => sum.private += 1,
                Fate::Hidden => sum.hidden += 1,
                Fate::Removed => sum.removed += 1,
                Fate::Used(_) => sum.used += 1,
            }
            for note in &file.diagnostics {
                match note.code().severity() {
                    Severity::Warning => sum.warnings += 1,
                    Severity::Note => sum.notes += 1,
                }
            }
            sum.warnings += file.more.warnings;
            sum.notes += file.more.notes;
        }
        sum
    }

    /// One line, without what there is none of; `None` when that is everything. What is on the site is told by its
    /// kinds on a `first` build, and after that by what became of it.
    pub fn line(&self, screen: &Screen, first: bool) -> Option<String> {
        let on: Vec<String> = if first {
            self.published().collect()
        } else {
            let counted = [(self.new, "new"), (self.changed, "changed")].into_iter().filter(|(count, _)| *count > 0);
            counted.map(|(count, what)| format!("{count} {what}")).collect()
        };
        let rest = [
            (Tone::Quiet, self.draft, Self::many(self.draft, "draft")),
            (Tone::Quiet, self.ahead, format!("{} waiting", self.ahead)),
            (Tone::Quiet, self.private, format!("{} private", self.private)),
            (Tone::Quiet, self.hidden, format!("{} hidden", self.hidden)),
            (Tone::Bad, self.removed, format!("{} removed", self.removed)),
            (Tone::Odd, self.skipped, format!("{} skipped", self.skipped)),
            (Tone::Odd, self.warnings, Self::many(self.warnings, "warning")),
            (Tone::Note, self.notes, Self::many(self.notes, "note")),
            (Tone::Quiet, self.same, format!("{} as before", self.same)),
        ];
        let rest = rest.into_iter().filter(|(_, count, _)| *count > 0).map(|(tone, _, text)| (tone, text));
        let told: Vec<String> = on
            .into_iter()
            .map(|text| (Tone::Strong, text))
            .chain(rest)
            .map(|(tone, text)| screen.tint(tone, &text))
            .collect();
        (!told.is_empty()).then(|| told.join(", "))
    }

    /// How many files are part of the site with no address of their own.
    pub fn used(&self) -> String {
        Self::many(self.used, "file")
    }

    /// What the files that are where they belong are, in a few words; those with no address of their own last.
    pub fn files(&self) -> String {
        let rest = [(self.used, format!("{} other", self.used)), (self.private, format!("{} private", self.private))];
        let rest = rest.into_iter().filter(|(count, _)| *count > 0).map(|(_, text)| text);
        self.published().chain(rest).collect::<Vec<_>>().join(", ")
    }

    fn published(&self) -> impl Iterator<Item = String> {
        self.published.iter().map(|(kind, count)| Self::many(*count, &kind.to_string()))
    }

    /// So many of what `one` is one of.
    pub fn many(count: usize, one: &str) -> String {
        format!("{count} {one}{}", if count == 1 { "" } else { "s" })
    }
}
