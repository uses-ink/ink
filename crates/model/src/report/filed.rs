use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use super::{Fate, FileReport, Record, Report};
use crate::{Code, Diagnostic, Excerpt, Special};

/// What became of one file and what there is to say of it, for whoever asks who is not shown the report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filed {
    /// The file's name.
    pub name: String,
    /// What it became.
    pub fate: Fate,
    /// What ink noticed inside it.
    pub notes: Vec<Remark>,
    /// How many more it noticed than the host keeps.
    pub more: usize,
}

/// What is told of the files of a folder: those that a list of so many bytes holds, and how many it has no room for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filing {
    /// Each with what became of it.
    pub files: Vec<Filed>,
    /// How many are left out.
    pub left: usize,
}

/// One note on a file, in words.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Remark {
    /// What it is.
    #[serde_as(as = "DisplayFromStr")]
    pub code: Code,
    /// The line it is on, counted from 1.
    pub line: Option<usize>,
    /// What is wrong there, in a sentence that needs no other.
    pub says: String,
    /// What was wanted or probably meant.
    pub detail: Option<String>,
}

impl Remark {
    /// The most letters of one of its sentences: what a writer wrote is quoted in it, which may be a whole picture.
    const TOLD: usize = 200;

    pub(super) fn of(note: &Diagnostic) -> Self {
        let says = Self::short(note.problem.to_string());
        let detail = note.problem.detail().map(Self::short);
        Self { code: note.code(), line: note.line, says, detail }
    }

    fn short(mut text: String) -> String {
        if let Some((end, _)) = text.char_indices().nth(Self::TOLD) {
            text.truncate(end);
            text.push('\u{2026}');
        }
        text
    }
}

impl Filed {
    /// How many times the bytes of a report what is filed of its files may take: enough to name ten thousand of them.
    const ROOM: u64 = 8;

    /// The most bytes of JSON that what is filed takes, where a report may take `report`.
    #[must_use]
    pub const fn room(report: u64) -> u64 {
        report.saturating_mul(Self::ROOM)
    }

    /// What a report says of each file that a writer meant to send, as far as a list of `most` bytes of JSON goes: a key
    /// that was sent comes first, then those with something to say of them.
    #[must_use]
    pub fn all(report: &Report, most: usize) -> Filing {
        let sent = report.files().iter().filter(|file| !matches!(file.fate, Fate::Hidden | Fate::Removed));
        let mut sent: Vec<&FileReport> = sent.collect();
        sent.sort_by_key(|file| (file.fate != Fate::Skipped(Code::FileKey), file.diagnostics.is_empty()));
        Filing::within(sent.into_iter().map(Self::of), most)
    }

    /// What it means for the site that its settings are in the way.
    const STAYS: &'static str = "your site stays as it was until it is right";

    /// What is said before all else where this keeps a site from being built.
    #[must_use]
    pub fn held(&self) -> Option<String> {
        if self.name != Special::Settings.to_string() || !matches!(self.fate, Fate::Skipped(_)) {
            return None;
        }
        let line = self.notes.first().and_then(|note| note.line);
        let at = line.map(|line| format!("line {line} of ")).unwrap_or_default();
        Some(format!("{at}{} is wrong: {}", self.name, Self::STAYS))
    }

    /// The settings file that keeps a site from being built for `code`, as far as `at` shows where.
    #[must_use]
    pub fn barred(code: Code, at: Option<&Excerpt>) -> Self {
        let line = at.and_then(|at| at.text.get(..at.span.start)).map(|above| above.matches('\n').count() + 1);
        let what = if at.is_some() { "does not parse" } else { "is not read" };
        let says = format!("it {what}, so {}", Self::STAYS);
        let detail = at.map(|at| Remark::short(at.label.clone()));
        let note = Remark { code, line, says, detail };
        Self { name: Special::Settings.to_string(), fate: Fate::Skipped(code), notes: vec![note], more: 0 }
    }

    fn of(file: &FileReport) -> Self {
        let notes = file.diagnostics.iter().map(Remark::of);
        let more = file.more.count();
        Self { name: file.name.as_str().to_owned(), fate: file.fate.clone(), notes: notes.collect(), more }
    }
}

impl Filing {
    /// What is in the way of a build, first, and then what the last good one made of the other files, which the site still
    /// is: as far as a list of `most` bytes of JSON goes.
    #[must_use]
    pub fn kept(barred: Option<Filed>, last: Option<&Record>, most: usize) -> Self {
        let named = barred.as_ref().map(|filed| filed.name.clone());
        let others = last.into_iter().flat_map(Record::filed).filter(|filed| Some(&filed.name) != named.as_ref());
        Self::within(barred.into_iter().chain(others), most)
    }

    /// Each of them that there is still room for in a list of `most` bytes of JSON: one that is large leaves the next
    /// their places.
    fn within(all: impl Iterator<Item = Filed>, most: usize) -> Self {
        // The brackets of the list and what is around it.
        let mut room = most.saturating_sub(2);
        let mut filing = Self::default();
        for filed in all {
            // What is written, escapes and all, and the comma after it: whoever reads it counts bytes.
            let bytes = serde_json::to_vec(&filed).map_or(usize::MAX, |json| json.len().saturating_add(1));
            match room.checked_sub(bytes) {
                Some(left) => {
                    room = left;
                    filing.files.push(filed);
                }
                None => filing.left += 1,
            }
        }
        filing
    }
}
