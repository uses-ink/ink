use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::BTreeMap;

use annotate_snippets::{Group, Level, Origin};
use model::{Code, Fate, FileReport, Name, Path, Severity, Visible};

use super::{Noted, PLACES};
use crate::excerpt::{self, Mark};
use crate::screen::Screen;
use crate::style::Tone;

/// Every note, one block for each kind: what it is, the places it is about, and what to do about it, once.
pub struct Notes<'a, 'l, F> {
    pub files: &'l [&'a FileReport],
    pub text: &'l F,
}

impl<'a, F: Fn(&Path) -> Option<Cow<'a, str>>> Notes<'a, '_, F> {
    /// The blocks, those to act on first.
    pub fn draw(&self, screen: &Screen) -> Vec<String> {
        let mut kinds: BTreeMap<Code, Vec<Noted<'a>>> = BTreeMap::new();
        for file in self.files {
            // Those are told of in a block of their own.
            for note in
                file.diagnostics.iter().filter(|note| !matches!(note.code(), Code::FileUnlinked | Code::FileGone))
            {
                kinds.entry(note.code()).or_default().push((file, note));
            }
        }
        // What keeps a file off the site matters more than what is odd in one that is on it.
        let off = |code: &Code, noted: &[Noted<'a>]| noted.iter().any(|(file, _)| file.fate == Fate::Skipped(*code));
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        // A key that got out comes before all.
        kinds.sort_by_key(|(code, noted)| (*code != Code::FileKey, Reverse(code.severity()), !off(code, noted)));
        let blocks = kinds.iter().map(|(code, noted)| {
            let mut block = screen.render(&[self.kind(*code, noted)]);
            block.push('\n');
            block
        });
        blocks.chain(self.uncounted(screen)).collect()
    }

    fn kind(&self, code: Code, noted: &[Noted<'a>]) -> Group<'a> {
        let level = match code.severity() {
            Severity::Note => Level::NOTE,
            Severity::Warning => Level::WARNING,
        };
        let mut says = noted.iter().map(|(_, note)| note.problem.to_string());
        let first = says.next().unwrap_or_default();
        // When they do not all say the same, each says its own at its place.
        let alike = says.all(|other| other == first);
        let title = if alike { Visible::of(&first) } else { code.many().to_owned() };
        let mut group = Group::with_title(level.primary_title(title).id(code.to_string()));
        let shown = noted.get(..PLACES).unwrap_or(noted);
        for beside in shown.chunk_by(|(one, _), (next, _)| one.name == next.name) {
            group = self.file(group, beside, alike);
        }
        let more = noted.len().saturating_sub(PLACES);
        let more = (more > 0).then(|| Level::NOTE.message(format!("and in {more} more places")));
        group.elements(more).element(Level::HELP.message(code.help()))
    }

    /// Adds the places in one file, drawn in one frame when they are in a text.
    fn file(&self, group: Group<'a>, noted: &[Noted<'a>], alike: bool) -> Group<'a> {
        let Some((file, _)) = noted.first() else { return group };
        let text = match &file.name {
            Name::Path(path) if noted.iter().any(|(_, note)| note.line.is_some()) => (self.text)(path),
            _ => None,
        };
        let marks = noted.iter().map(|(_, note)| {
            let own = (!alike).then(|| note.problem.to_string());
            let says = own.into_iter().chain(note.problem.detail());
            (text.as_deref().and_then(|text| note.span(text)), says.reduce(|says, detail| format!("{says}, {detail}")))
        });
        let (placed, whole): (Vec<_>, Vec<_>) = marks.partition(|(span, _)| span.is_some());
        let placed: Vec<Mark> =
            placed.into_iter().filter_map(|(span, label)| Some(Mark { span: span?, label })).collect();
        let group = match text.filter(|_| !placed.is_empty()) {
            Some(text) => group.element(excerpt::place(file.name.as_str(), text, placed)),
            None => group.element(Origin::path(file.name.as_str())),
        };
        let says = whole.into_iter().filter_map(|(_, label)| label);
        group.elements(says.map(|label| Level::NOTE.message(Visible::of(&label))))
    }

    /// A line for each file with more notes than the host keeps.
    fn uncounted(&self, screen: &Screen) -> Option<String> {
        let over = self.files.iter().filter(|file| file.more.count() > 0);
        let lines = over.map(|file| format!("{} more in {}", file.more.count(), file.name));
        let lines: String = lines.map(|line| screen.tint(Tone::Quiet, &line) + "\n").collect();
        (!lines.is_empty()).then_some(lines)
    }
}
