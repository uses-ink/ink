//! The pictures and files that were sent and are not on the site for want of a page that shows them.

use std::fmt;

use model::{Code, Fate, FileReport, Gone, Media, Name, Path, Special, Still, Unlinked, Visible};

use crate::columns::Columns;
use crate::screen::Screen;
use crate::style::Tone;
use crate::words::Line;

/// Those of the files with news.
pub struct Strays<'a>(pub &'a [&'a FileReport]);

/// How a page shows a picture, or links to any other file.
struct Markdown<'a>(&'a Path);

impl Strays<'_> {
    /// The most of them that are named.
    const NAMED: usize = 3;

    /// The one block for those that were not on the site before, if there is any.
    pub fn draw(&self, screen: &Screen) -> Option<String> {
        let paths = self.paths(None);
        match paths.as_slice() {
            [] => None,
            [one] => Some(Self::one(one, screen)),
            [first, ..] => Some(Self::many(first, &paths, screen)),
        }
    }

    /// Those that are off their address since this build, as that may be known elsewhere: said after what was noted
    /// in the files, where the cause is.
    pub fn gone(&self, screen: &Screen) -> Option<String> {
        let said = [Still::Unlinked, Still::Draft].map(|still| self.said(still, screen));
        let said: String = said.into_iter().flatten().collect();
        (!said.is_empty()).then_some(said)
    }

    /// The one warning for those that are still there in this way.
    fn said(&self, still: Still, screen: &Screen) -> Option<String> {
        let warning = screen.tint(Tone::Odd, "warning:");
        let paths = self.paths(Some(still));
        match paths.as_slice() {
            [] => None,
            [one] => Some(format!("{warning} {}\n", Visible::line(&Gone(one, still).to_string()))),
            [..] => {
                let (count, names) = (paths.len(), Self::names(&paths));
                if still == Still::Draft {
                    let head = "files are off their old address, for only drafts show them now";
                    return Some(format!("{warning} {count} {head}: {names}\n"));
                }
                let head =
                    format!("{warning} {count} files are off your site, for no page links to them now: {names}\n");
                // A picture comes back with the page that shows it; any other file may be handed out by its address.
                let file = paths.iter().find(|path| !Markdown::picture(path));
                let help = file.map(|file| {
                    let line = Visible::line(&Unlinked(file).to_string());
                    format!("  help: to keep one at its address, in {}: {line}\n", Special::Settings)
                });
                Some(head + &help.unwrap_or_default())
            }
        }
    }

    /// Those that lost their address in this build in the way of `still`; without one, those that no page links to
    /// and that had none before.
    fn paths(&self, still: Option<Still>) -> Vec<&Path> {
        let gone = |file: &FileReport| file.diagnostics.iter().any(|note| note.code() == Code::FileGone);
        // One that was surely meant as a page is told what makes it one.
        let meant = |file: &FileReport| file.diagnostics.iter().any(|note| note.code() == Code::FilePage);
        let taken = self.0.iter().filter(|file| match still {
            None => file.fate == Fate::Unlinked && !gone(file) && !meant(file),
            Some(Still::Unlinked) => file.fate == Fate::Unlinked && gone(file),
            Some(Still::Draft) => matches!(file.fate, Fate::Shut(..)) && gone(file),
        });
        taken.filter_map(|file| Self::path(file)).collect()
    }

    fn path(file: &FileReport) -> Option<&Path> {
        match &file.name {
            Name::Path(path) => Some(path),
            Name::Other(_) => None,
        }
    }

    fn one(path: &Path, screen: &Screen) -> String {
        let name = Visible::line(path.as_str());
        let picture = Markdown::picture(path);
        let (does, how) =
            if picture { ("shows", "to show it, in a page") } else { ("links to", "to link to it, in a page") };
        let head = format!("{name} is in your folder. it is on your site once a page {does} it.\n");
        let row = |what: String, how: String| [Line::from(what), Line::from(how)];
        let key = format!("to give out its address, in {}", Special::Settings);
        let rows =
            vec![row(how.to_owned(), Markdown(path).to_string()), row(key, Visible::line(&Unlinked(path).to_string()))];
        let rows = Columns(rows.into_iter().map(|[what, how]| [Line::from("  ").then(what), how]).collect());
        head + &rows.draw(screen)
    }

    /// The first few by name, and how many more there are.
    fn names(paths: &[&Path]) -> String {
        // A line that says there is one more takes as much room as that one.
        let shown = if paths.len() == Self::NAMED + 1 { paths.len() } else { Self::NAMED };
        let mut names: Vec<String> = paths.iter().take(shown).map(|path| Visible::line(path.as_str())).collect();
        if paths.len() > shown {
            names.push(format!("and {} more", paths.len() - shown));
        }
        names.join(", ")
    }

    /// The line that shows them all, when they are pictures of one folder.
    fn album(paths: &[&Path]) -> Option<String> {
        let folder = paths.first()?.parent()?;
        let of = |path: &&Path| Markdown::picture(path) && path.parent().as_ref() == Some(&folder);
        paths.iter().all(of).then(|| format!("![]({})", Markdown::address(&format!("{folder}/"))))
    }

    fn many(first: &Path, paths: &[&Path], screen: &Screen) -> String {
        let head = "note: no page shows or links to these, so they are not on your site";
        let help = Self::album(paths).map_or_else(
            || {
                let key = Visible::line(&Unlinked(first).to_string());
                format!("link to one, {}, or name it in {}: {key}", Markdown(first), Special::Settings)
            },
            |album| format!("to show them all, on a line of its own in a page: {album}"),
        );
        format!("{}\n  {}\n  help: {help}\n", screen.tint(Tone::Note, head), Self::names(paths))
    }
}

impl Markdown<'_> {
    /// Spaces and brackets end an address in markdown, which angle brackets keep whole.
    fn address(path: &str) -> String {
        let name = Visible::line(path);
        if name.contains([' ', '(', ')']) { format!("<{name}>") } else { name }
    }

    fn picture(path: &Path) -> bool {
        path.extension().is_some_and(|extension| Media::picture(&extension).is_some())
    }
}

impl fmt::Display for Markdown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let to = Self::address(self.0.as_str());
        if Self::picture(self.0) {
            write!(f, "![what it shows]({to})")
        } else {
            let called = Visible::line(self.0.stem());
            write!(f, "[my {called}]({to})")
        }
    }
}
