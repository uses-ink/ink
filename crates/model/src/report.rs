mod fate;
mod filed;
mod more;
mod name;
mod note;
mod record;
mod show;
mod sole;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use crate::{Code, Hash, Path, Problem, Still};

pub use fate::{Change, Fate, Kind, Off};
pub use filed::{Filed, Filing, Remark};
pub use more::More;
pub use name::Name;
pub use note::Diagnostic;
pub use record::Record;
use record::Seen;
pub use sole::Sole;

/// What happened to every file of a build, and to the site as a whole.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    files: Vec<FileReport>,
    /// The most notes kept for one file; `None` keeps all.
    most: Option<usize>,
}

/// The line of one file in the [`Report`] that gave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileId(usize);

/// One file and what ink did with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileReport {
    /// The file's name as the host saw it.
    pub name: Name,
    /// Compared with the previous build.
    pub change: Change,
    /// Whether its line says something the last build's did not.
    pub fresh: bool,
    /// What it became.
    pub fate: Fate,
    /// What ink noticed inside it.
    pub diagnostics: Vec<Diagnostic>,
    /// How many more there were than the host keeps.
    pub more: More,
}

impl Report {
    /// An empty report that keeps the first `most` notes of each file and counts the rest.
    #[must_use]
    pub fn within(most: usize) -> Self {
        Self { files: Vec::new(), most: Some(most) }
    }

    /// Adds the line of a file: what became of it and what was noticed inside it.
    pub fn add(&mut self, name: impl Into<Name>, fate: Fate, notes: Vec<Diagnostic>) -> FileId {
        self.files.push(FileReport::new(name.into(), fate));
        let line = FileId(self.files.len() - 1);
        self.note(line, notes);
        line
    }

    /// Adds the line of a file left out of the site for `problem`, with what was noticed before.
    pub fn leave(&mut self, name: impl Into<Name>, problem: Problem, notes: Vec<Diagnostic>) -> FileId {
        let fate = Fate::Skipped(Code::from(&problem));
        self.add(name, fate, std::iter::once(problem.into()).chain(notes).collect())
    }

    /// Adds notes to the line of a file.
    pub fn note(&mut self, at: FileId, notes: impl IntoIterator<Item = Diagnostic>) {
        if let Some(file) = self.files.get_mut(at.0) {
            let mut notes = notes.into_iter();
            let room = self.most.map_or(usize::MAX, |most| most.saturating_sub(file.diagnostics.len()));
            file.diagnostics.extend(notes.by_ref().take(room));
            notes.for_each(|note| file.more.add(note.code().severity()));
        }
    }

    /// Notes `problem` on the line of a file in place of what `code` said there, which it says better.
    pub fn instead(&mut self, at: FileId, code: Code, problem: Problem) {
        if let Some(file) = self.files.get_mut(at.0) {
            file.diagnostics.retain(|note| note.code() != code);
        }
        self.note(at, [problem.into()]);
    }

    /// Every file's line.
    #[must_use]
    pub fn files(&self) -> &[FileReport] {
        &self.files
    }

    /// Where the line of a file is, while the site is put together; for a folder, that of the first file in it.
    #[must_use]
    pub fn line(&self, path: &Path) -> Option<FileId> {
        self.files
            .iter()
            .position(|file| {
                let rest = file.name.as_str().strip_prefix(path.as_str());
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
            .map(FileId)
    }

    /// The line of a file, by name.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&FileReport> {
        self.files.iter().find(|file| file.name.as_str() == name)
    }

    /// Every diagnostic of every file.
    pub fn diagnostics(&self) -> impl Iterator<Item = &Diagnostic> {
        self.files.iter().flat_map(|file| &file.diagnostics)
    }

    /// The finished report: how each file changed from the build that left `before` to this one, which holds
    /// `now`, a line for each that is gone, all sorted by name; and what this build leaves for the next.
    /// `before` is `None` on a first build.
    #[must_use]
    pub fn since(mut self, before: Option<&Record>, now: &BTreeMap<Path, Hash>) -> (Self, Record) {
        let mut record = Vec::with_capacity(self.files.len());
        for file in &mut self.files {
            file.diagnostics.sort_by_key(|note| (note.line, note.code()));
            let Name::Path(path) = &file.name else {
                file.fresh = before.is_none() || !file.diagnostics.is_empty() || file.more.count() > 0;
                continue;
            };
            let seen = before.and_then(|before| before.get(path));
            let (hash, told, promised) = (now.get(path).copied(), file.told(), BTreeSet::new());
            let is = Seen { hash, told, fate: file.fate.clone(), promised };
            file.change = match seen {
                Some(seen) if seen.hash == is.hash => Change::Same,
                Some(_) => Change::Changed,
                None => Change::New,
            };
            file.fresh = file.change != Change::Same || seen.is_none_or(|seen| seen.told != is.told);
            record.push((path.clone(), is));
            // An address may be known elsewhere, so that it is gone is said once, over that nothing links to it. What
            // the next build compares with is what it will say itself.
            if matches!(seen.map(|seen| &seen.fate), Some(Fate::Published(..))) {
                file.gone(&path.clone());
            }
        }
        // A file the scan refused has a line, and is not gone.
        let told: BTreeSet<&str> = self.files.iter().map(|file| file.name.as_str()).collect();
        let gone = before.into_iter().flat_map(Record::paths).filter(|path| !told.contains(path.as_str()));
        let gone: Vec<FileReport> = gone
            .map(|path| FileReport { change: Change::Removed, ..FileReport::new(path.into(), Fate::Removed) })
            .collect();
        self.files.extend(gone);
        self.files.sort_by(|a, b| a.name.as_str().cmp(b.name.as_str()));
        // What is gone is told once: the next build does not look for it.
        (self, record.into_iter().collect())
    }

    /// Makes news of what was `sent` by whoever hears this, a file or all in a folder, that is as it was at the last build:
    /// it came with that one, which told somebody else.
    pub fn renew(&mut self, sent: &BTreeMap<Path, Change>) {
        if sent.is_empty() {
            return;
        }
        for file in self.files.iter_mut().filter(|file| file.change == Change::Same) {
            let Name::Path(path) = &file.name else { continue };
            let mut above = std::iter::successors(Some(path.clone()), Path::parent);
            if let Some(change) = above.find_map(|path| sent.get(&path)) {
                (file.change, file.fresh) = (*change, true);
            }
        }
    }

    /// The lines that say something the last build's report did not, and how many files the others are about.
    pub fn news(&self) -> (impl Iterator<Item = &FileReport>, usize) {
        let same = self.files.iter().filter(|file| !file.fresh).count();
        (self.files.iter().filter(|file| file.fresh), same)
    }

    /// The one file that was sent since the last build, when there is one alone and it is on the site or was left out of it.
    #[must_use]
    pub fn sole(&self) -> Option<Sole> {
        let mut sent = self.files.iter().filter(|file| match file.name {
            Name::Path(_) => matches!(file.change, Change::New | Change::Changed),
            // How one that has no path changed is not known: it is news once.
            Name::Other(_) => file.fresh,
        });
        let file = sent.next().filter(|_| sent.next().is_none())?;
        match (&file.fate, &file.name) {
            (Fate::Published(_, route), _) => Some(Sole::At(route.clone())),
            (Fate::Draft(Some(route)) | Fate::Shut(_, Some(route)), _) => Some(Sole::Draft(route.clone())),
            (Fate::Skipped(Code::FileKey), Name::Path(path)) => Some(Sole::Key(path.clone())),
            (Fate::Skipped(_), Name::Path(path)) => Some(Sole::Off(path.clone())),
            _ => None,
        }
    }
}

impl FileReport {
    fn new(name: Name, fate: Fate) -> Self {
        Self { name, change: Change::New, fresh: true, fate, diagnostics: Vec::new(), more: More::default() }
    }

    /// Says that the file at `path`, which was on the site, is not at its address any more, when that is so.
    fn gone(&mut self, path: &Path) {
        let said = |still| Problem::FileGone(path.clone(), still).into();
        match self.fate {
            Fate::Unlinked => {
                for note in self.diagnostics.iter_mut().filter(|note| note.code() == Code::FileUnlinked) {
                    *note = said(Still::Unlinked);
                }
            }
            Fate::Shut(..) => self.diagnostics.push(said(Still::Draft)),
            _ => {}
        }
    }

    /// What its line says, whatever the file holds.
    fn told(&self) -> Hash {
        Hash::digest(&(&self.fate, &self.diagnostics, self.more))
    }
}
