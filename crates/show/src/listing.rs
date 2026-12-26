mod notes;
mod private;
mod rows;
mod sum;
#[cfg(test)]
mod tests;
mod unlinked;

use std::borrow::Cow;

use model::{Address, Change, Code, Diagnostic, Fate, FileReport, Key, Kind, Path, Problem, Report, Visible, YearLast};

use crate::glyph;
use crate::screen::Screen;
use crate::style::Tone;
use notes::Notes;
use rows::Rows;
use sum::Sum;
use unlinked::Strays;

/// A build's report: what became of the files, what was noticed in them, one block for each kind of thing, and a
/// sum at the end, where the eye lands. It says nothing of files as they were at the last build.
pub struct Listing<'a, F> {
    /// The report.
    pub report: &'a Report,
    /// Where the site is, when it is there to be opened: its addresses are links then.
    pub site: Option<&'a Address>,
    /// Which files have a row.
    pub rows: Shown,
    /// The text of a file as it was read, to draw the lines notes point at.
    pub text: F,
}

/// Which files of a report have a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// Every one when they are few; else each folder has one, and each file that is not on the site.
    Glance,
    /// Every one.
    All,
    /// Those that are not on the site: the others are where one looks for them.
    Off,
}

/// The most places drawn of one kind: past that one sees what it is, and the rest are counted.
const PLACES: usize = 5;

/// A note and the file it is about.
type Noted<'a> = (&'a FileReport, &'a Diagnostic);

impl<'a, F: Fn(&Path) -> Option<Cow<'a, str>>> Listing<'a, F> {
    /// Writes it to standard error.
    pub fn print(&self) {
        Screen::print(&self.draw(&Screen::stderr()));
    }

    /// The report, drawn for `screen`.
    #[must_use]
    pub fn draw(&self, screen: &Screen) -> String {
        let (news, same) = self.report.news();
        let news: Vec<&FileReport> = news.collect();
        // On a first build everything is new, so saying it on every row says nothing.
        let first = self.report.files().iter().all(|file| file.change == Change::New);
        let rows = Rows { files: &news, first, site: self.site, shown: self.rows }.draw(screen);
        let strays = Strays(&news);
        let (unlinked, gone) = (strays.draw(screen), strays.gone(screen));
        let notes = Notes { files: &news, text: &self.text }.draw(screen);
        let sum = Sum::of(news.iter().copied(), same);
        let sum = sum.line(screen, first).unwrap_or_else(|| self.nothing(&sum));
        // Not where all of it is told again, on each look.
        let private = private::folders(self.report).filter(|_| self.rows != Shown::Off);
        let told = [self.undated(&news), private].into_iter().flatten();
        let told: Vec<String> = told.map(|line| screen.tint(Tone::Note, &line) + "\n").collect();
        let keys: String =
            Self::keys(&news, screen.sign(glyph::WRONG)).map(|line| screen.tint(Tone::Bad, &line) + "\n").collect();
        let keys = (!keys.is_empty()).then_some(keys);
        let last = [Some(format!("{sum}\n")), keys];
        let after = gone.into_iter().chain(told).collect();
        [rows, unlinked.into_iter().collect(), notes, after, last.into_iter().flatten().collect()].concat().join("\n")
    }

    /// Why the first writing without a date is in no feed: said when it comes, and not again.
    fn undated(&self, news: &[&FileReport]) -> Option<String> {
        let page = |file: &&FileReport| matches!(file.fate, Fate::Published(Kind::Page, _));
        let first = self.report.files().iter().filter(page).all(|file| file.change == Change::New);
        // Not where all of it is told again, on each look.
        let file = news.iter().copied().find(page).filter(|_| first && self.rows != Shown::Off)?;
        // One whose date was typed the wrong way round has been told of that.
        let turned = |note: &Diagnostic| match &note.problem {
            Problem::NameDate(text) => YearLast::is(text),
            Problem::FrontValue(misfit) => misfit.key == Key::Date && YearLast::is(&misfit.text),
            _ => false,
        };
        if file.diagnostics.iter().any(turned) {
            return None;
        }
        let name = Visible::line(file.name.as_str());
        Some(format!(
            "{name} has no date, so it is a page and not in your feed;\na name like yyyy-mm-dd-title.md, or date: in its front matter, makes it a post"
        ))
    }

    /// A line of its own for each private key that was sent: it is kept, and has to be dealt with.
    fn keys(news: &[&FileReport], cross: &'static str) -> impl Iterator<Item = String> {
        let keys = news.iter().filter(|file| file.fate == Fate::Skipped(Code::FileKey));
        keys.map(move |file| {
            let name = Visible::line(file.name.as_str());
            format!("{cross} {name} holds a private key: take it out, and make a new one")
        })
    }

    /// What there is to say when no page or picture is counted. A readme alone is a site: it is its home page.
    fn nothing(&self, sum: &Sum) -> String {
        match self.report.files() {
            [] => "the folder is empty".to_owned(),
            _ => sum.used(),
        }
    }
}
