use std::collections::BTreeSet;

use model::{Code, Path, Severity, Visible};
use show::{Columns, Line, Page, Tone};
use tui::{Hint, Key};

use super::super::say::Say;
use super::Visit;
use super::view::{Items, hint};
use crate::press::Told;

/// One thing to fix: a note on a line of a file.
#[derive(Debug)]
pub struct Fix {
    pub name: String,
    pub line: Option<usize>,
    pub code: Code,
    pub says: String,
}

/// How all of the site stands, as far as a visit has asked since the folder last changed.
#[derive(Debug)]
pub enum Stood {
    Unasked,
    /// What was told before the folder changed.
    Stale(Told),
    /// There is nothing in the folder.
    Empty,
    Built(Told),
}

impl Stood {
    /// The folder is another now.
    pub(super) fn age(&mut self) {
        *self = match std::mem::replace(self, Self::Unasked) {
            Self::Built(told) | Self::Stale(told) => Self::Stale(told),
            Self::Unasked | Self::Empty => Self::Unasked,
        };
    }

    /// Takes what a build says now. One that is refused knows of the file in its way alone: what was told of the others
    /// stands, as the site does.
    pub(super) fn renew(&mut self, told: Option<Told>) {
        let before = std::mem::replace(self, Self::Empty);
        let Some(mut told) = told else { return };
        if let Self::Stale(before) = before
            && !told.live
        {
            let named: BTreeSet<&str> = told.files.files.iter().map(|file| file.name.as_str()).collect();
            let kept = before.files.files.into_iter().filter(|file| !named.contains(file.name.as_str()));
            let kept = kept.collect::<Vec<_>>();
            drop(named);
            told.files.files.extend(kept);
        }
        *self = Self::Built(told);
    }

    pub(super) const fn told(&self) -> Option<&Told> {
        match self {
            Self::Built(told) => Some(told),
            Self::Unasked | Self::Stale(_) | Self::Empty => None,
        }
    }
}

/// The first tab: how the site stands, what there is to fix, and then what else there is to see.
impl Visit<'_> {
    /// How all of it stands, built once for each state of the folder: a writer's builds are paced.
    pub(super) async fn stood(&mut self) -> Option<&Told> {
        if matches!(self.stood, Stood::Unasked | Stood::Stale(_)) {
            let told = self.talk.built(self.desk).await;
            self.stood.renew(told);
        }
        self.stood.told()
    }

    pub(super) async fn front(&mut self) -> (Page, Vec<Hint>) {
        let told = self.stood().await;
        let fixes: Vec<Fix> = told.map(|told| Self::fixes(&told.files.files)).unwrap_or_default();
        // How many more notes there are than the host keeps words for.
        let more: usize = told.map_or(0, |told| told.files.files.iter().map(|file| file.more).sum());
        let told = self.stood.told();
        let mut page = self.talk.greeting(self.desk, told);
        // Why it is not live, which no row says.
        if let Some(told) = told.filter(|told| !told.live) {
            // Where a row says what is in the way, to say it above would be to say it twice.
            page = if !fixes.is_empty() {
                page
            } else if told.report.is_empty() {
                told.end.iter().cloned().fold(page, Page::line).gap()
            } else {
                page.drawn(told.report.trim_end_matches('\n'))
            };
        }
        if told.is_none() {
            page = page.then(self.talk.first_steps());
        }
        page = self.talk.domain_lines(self.desk).into_iter().fold(page, |page, line| page.line(line).gap());
        let mut hints = Vec::new();
        if !fixes.is_empty() {
            let many = if fixes.len() == 1 { "1 thing".to_owned() } else { format!("{} things", fixes.len()) };
            let many = if more > 0 { format!("{many}, and {more} more") } else { many };
            let head = Say::head("to fix", many);
            page = page.line(head).picks(Columns(fixes.iter().map(Self::fix_row).collect()));
            hints.push(hint(Key::Enter, "enter", "open"));
            self.items = Items::Fixes(fixes);
        }
        hints.push(hint(Key::Char('c'), "c", "copy link"));
        page = self.desk.photos.waiting().into_iter().fold(page, |page, waiting| page.line(waiting).gap());
        page = self.talk.lately(self.desk).into_iter().fold(page, |page, line| page.line(line).gap());
        (page.tiles(self.talk.around(self.desk).into_iter().flatten()), hints)
    }

    /// Every warning of every file, a key that got out first.
    fn fixes(filed: &[model::Filed]) -> Vec<Fix> {
        let noted = filed.iter().flat_map(|file| file.notes.iter().map(move |note| (file, note)));
        let warned = noted.filter(|(_, note)| note.code.severity() == Severity::Warning);
        let mut fixes: Vec<Fix> = warned
            .map(|(file, note)| Fix {
                name: file.name.clone(),
                line: note.line,
                code: note.code,
                says: note.says.clone(),
            })
            .collect();
        fixes.sort_by(|a, b| {
            (a.code != Code::FileKey, &a.name, a.line).cmp(&(b.code != Code::FileKey, &b.name, b.line))
        });
        fixes
    }

    fn fix_row(fix: &Fix) -> [Line; 2] {
        let name = Visible::line(&fix.name);
        let place = fix.line.map_or(name.clone(), |line| format!("{name}:{line}"));
        let tone = if fix.code == Code::FileKey { Tone::Bad } else { Tone::Strong };
        [tone.say(place).into(), Visible::line(&fix.says).into()]
    }

    /// The file a fix is about, from the line it is on.
    pub(super) fn mend_at(&self, fix: &Fix) -> Page {
        match fix.name.parse::<Path>() {
            Ok(path) if self.desk.inbox.read(&path).is_ok() => self.file(&path, fix.line),
            // A folder, or a name that is none: the note is all there is to see.
            _ => Page::default()
                .line(Tone::Strong.say(Visible::line(&fix.name)))
                .gap()
                .line(Visible::line(&fix.says))
                .line(Tone::Quiet.say(fix.code.help())),
        }
    }
}
