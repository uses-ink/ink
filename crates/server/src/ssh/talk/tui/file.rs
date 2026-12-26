use std::io::Read as _;

use model::{Code, Fate, Filed, Kind, Path, Place, Remark, Size, Visible};
use show::{Columns, Line, Page, Tone, glyph};
use site::Blob;
use tokio::task::block_in_place;

use super::Visit;

/// What is beside a list of files: all that is known of one, and its text.
impl Visit<'_> {
    /// How much of a file is shown.
    const SHOWN: u64 = 64 << 10;
    /// How far apart the stops of a tab are.
    const TAB: usize = 4;

    /// What is in a file or a folder.
    pub(super) fn look(&self, path: &Path, folder: bool) -> Page {
        if !folder {
            return self.file(path, None, &mut None);
        }
        let name = Tone::Strong.say(format!("{}/", Visible::line(path.as_str())));
        match block_in_place(|| self.desk.inbox.list(&Place::At(path.clone()))) {
            Ok(list) if list.is_empty() => Page::default().line(name).gap().line(Tone::Quiet.say("nothing is in it")),
            Ok(list) => {
                let rows = list.iter().map(|(name, found)| {
                    let slash = if found.folder { "/" } else { "" };
                    [Line::from(format!("{}{slash}", Visible::line(name)))]
                });
                Page::default().line(name).gap().rows(Columns(rows.collect()))
            }
            Err(error) => Self::refused(&error),
        }
    }

    /// A file: what became of it, what to fix in it, and its text, which is seen from line `at` when one is named;
    /// `over` is taken from there to go above that line.
    pub(super) fn file(&self, path: &Path, at: Option<usize>, over: &mut Option<Page>) -> Page {
        let mut bytes = Vec::new();
        let file = match block_in_place(|| self.desk.inbox.read(path)) {
            Ok(file) => file,
            Err(error) => return Self::refused(&error),
        };
        let size = file.metadata().map(|held| held.len()).unwrap_or_default();
        // What cannot be read whole is shown as far as it was.
        if let Err(error) = block_in_place(|| file.take(Self::SHOWN + 1).read_to_end(&mut bytes)) {
            tracing::debug!(handle = %self.desk.handle, %error, "a file was not read whole");
        }
        let filed = self.said_of(path);
        let mut page = Page::default().line(Tone::Strong.say(Visible::line(path.as_str())));
        page = self.became(page, filed, Size(size));
        let notes: &[Remark] = filed.map_or(&[], |file| &file.notes);
        for note in notes.iter().filter(|note| note.line.is_none()) {
            page = Self::remark(page.gap(), note, 0);
        }
        let page = page.gap();
        // Told from the bytes too: no build may have said so of it yet.
        if site::Key::held(&bytes) || notes.iter().any(|note| note.code == Code::FileKey) {
            return page.line(Tone::Quiet.say("a private key is not shown here"));
        }
        // A letter may be cut in two at the end of what is shown.
        let sent = Blob::from(String::from_utf8_lossy(&bytes).into_owned().into_bytes());
        // As the notes count its lines.
        let Some(text) = sent.text().ok().filter(|text| !text.contains('\0')) else {
            return page.line(Tone::Quiet.say("not a text file"));
        };
        let page = Self::text(page, &text, notes, at, over);
        if bytes.len() as u64 <= Self::SHOWN {
            return page;
        }
        let part = format!("the first {}", Size(Self::SHOWN));
        page.gap().line(Tone::Quiet.say(format!("only {part} is shown"))).part(part)
    }

    /// A line with blanks for its tabs, up to the next stop, as an editor shows it.
    fn spread(line: &str) -> String {
        let mut out = String::new();
        for letter in line.chars() {
            if letter == '\t' {
                let blanks = Self::TAB - out.chars().count() % Self::TAB;
                out.extend(std::iter::repeat_n(' ', blanks));
            } else {
                out.push(letter);
            }
        }
        out
    }

    /// Its kind and size, its address, and why it is not where one may look for it.
    fn became(&self, page: Page, filed: Option<&Filed>, size: Size) -> Page {
        let Some(file) = filed else { return page.line(Tone::Quiet.say(size.to_string())) };
        let kind = Line::from(file.fate.word()).and("  ").and(Tone::Quiet.say(size.to_string()));
        let page = page.line(kind);
        let page = match Self::route(file) {
            Some(route) => page.line(self.link(route)),
            None => page,
        };
        let why = match &file.fate {
            Fate::Published(Kind::Page, _) => "it has no date, so it is not in your feed",
            Fate::Draft(Some(_)) => "nothing leads to it: whoever has this address can read it",
            Fate::Draft(None) => "a draft, so it is not on your site",
            Fate::Shut(_, Some(_)) => "only a draft shows it: whoever has this address can see it",
            Fate::Shut(_, None) => "a draft shows it, so it goes where that draft does",
            Fate::Ahead(_) => "it comes to your site on that day",
            Fate::Private => "private, for the _ in its path: it is not on your site",
            // A key's own note says where it is not.
            // Its note says why.
            Fate::Published(..)
            | Fate::Used(_)
            | Fate::Unlinked
            | Fate::Hidden
            | Fate::Removed
            | Fate::Skipped(Code::FileKey) => {
                return page;
            }
            Fate::Skipped(_) => "it is not on your site",
        };
        page.line(Tone::Quiet.say(why))
    }

    /// A note under what it is about, set in as far as `edge` is wide.
    fn remark(page: Page, note: &Remark, edge: usize) -> Page {
        // Plain, so that it is read on any background: the number of its line has the colour.
        let said = std::iter::once(&note.says).chain(&note.detail);
        let set = |says: &str| format!("{:edge$}{says}", "");
        let page = said.enumerate().fold(page, |page, (nth, says)| {
            let says = Visible::line(says);
            // Among the lines of a file, a sign tells what is said from what they wrote.
            page.line(match edge.checked_sub(2).filter(|_| nth == 0) {
                Some(before) => Line::from(Tone::Odd.say(format!("{:before$}{} ", "", glyph::NOTE))).and(says),
                None => set(&says).into(),
            })
        });
        page.line(Tone::Quiet.say(set(&note.code.help())))
    }

    /// The text, with each note under its line, and the lines numbered where there are notes to find.
    fn text(page: Page, text: &str, notes: &[Remark], at: Option<usize>, over: &mut Option<Page>) -> Page {
        let numbered = notes.iter().any(|note| note.line.is_some());
        let wide = text.lines().count().to_string().len();
        text.lines().enumerate().fold(page, |page, (above, line)| {
            let nth = above + 1;
            let page = match at {
                Some(at) if at == nth => over.take().into_iter().fold(page.here(), Page::then),
                _ => page,
            };
            let line = Visible::line(&Self::spread(line));
            if !numbered {
                return page.line(line);
            }
            let under = notes.iter().filter(|note| note.line == Some(nth));
            let tone = if under.clone().next().is_some() { Tone::Odd } else { Tone::Quiet };
            let page = page.line(Line::from(tone.say(format!("{nth:>wide$}  "))).and(line));
            under.fold(page, |page, note| Self::remark(page, note, wide + 2))
        })
    }
}
