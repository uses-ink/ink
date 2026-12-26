use model::{Address, Change, Fate, FileReport};

use crate::columns::Columns;
use crate::screen::Screen;
use crate::style::Tone;
use crate::words::{Line, Words};

/// One row, before its columns are as wide as each other: what it is about, what became of it, and where it is.
pub struct Row([Line; 3]);

impl Row {
    /// The row of a file.
    pub fn of(file: &FileReport, first: bool, site: Option<&Address>) -> Self {
        let mark = Words::mark(if first { Change::Same } else { file.change });
        let (tone, route) = match &file.fate {
            Fate::Published(_, route) | Fate::Draft(Some(route)) | Fate::Shut(_, Some(route)) => {
                (Tone::Quiet, Some(route))
            }
            Fate::Skipped(_) => (Tone::Odd, None),
            Fate::Removed => (Tone::Bad, None),
            Fate::Used(_)
            | Fate::Draft(None)
            | Fate::Shut(_, None)
            | Fate::Ahead(_)
            | Fate::Private
            | Fate::Unlinked
            | Fate::Hidden => (Tone::Quiet, None),
        };
        let name = Line::from(mark).and(" ").and(file.name.as_str().to_owned());
        let place = route.map_or_else(Line::default, |route| {
            let place = Words::from(route.as_str().to_owned());
            site.map_or(place.clone(), |site| place.to(site.at(route))).into()
        });
        Self([name, tone.say(file.fate.word()).into(), place])
    }

    /// The row of a folder and what is in it.
    pub fn folder(name: String, holds: String) -> Self {
        Self([Line::from("  ").and(name), Tone::Quiet.say(holds).into(), Line::default()])
    }

    /// The rows under each other, each column as wide as its widest.
    pub fn table(rows: Vec<Self>, screen: &Screen) -> String {
        Columns(rows.into_iter().map(|Self(row)| row).collect()).draw(screen)
    }
}
