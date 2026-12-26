mod row;

use std::collections::BTreeMap;

use model::{Address, Fate, FileReport, Name};
use row::Row;

use super::Shown;
use super::sum::Sum;
use crate::screen::Screen;
use crate::style::Tone;

/// The files with news, a row each when they are few; else a row for each folder at the top, and under those the
/// files that are not on the site, which are the ones to look at.
pub struct Rows<'a> {
    pub files: &'a [&'a FileReport],
    /// Whether this is the first build.
    pub first: bool,
    /// Where the site is.
    pub site: Option<&'a Address>,
    /// Which of them have one.
    pub shown: Shown,
}

impl Rows<'_> {
    /// The most rows of one kind that are taken in at a glance.
    const MOST: usize = 12;

    /// Blocks of rows.
    pub fn draw(&self, screen: &Screen) -> Vec<String> {
        // What is not linked has a block of its own, unless a row for every file is asked for.
        let told =
            |file: &&FileReport| file.fate != Fate::Hidden && (self.shown == Shown::All || file.fate != Fate::Unlinked);
        let told: Vec<&FileReport> = self.files.iter().copied().filter(told).collect();
        let few = told.len() <= Self::MOST;
        let (fine, odd): (Vec<_>, Vec<_>) = told.iter().copied().partition(|file| Self::fine(file));
        let fine = match self.shown {
            Shown::All => return self.table(&told, screen).into_iter().collect(),
            Shown::Glance if few => return self.table(&told, screen).into_iter().collect(),
            Shown::Glance => fine,
            Shown::Off => Vec::new(),
        };
        // A line that says there is one more takes as much room as that one.
        let shown = odd.get(..Self::MOST).filter(|shown| odd.len() - shown.len() > 1).unwrap_or(&odd);
        let folders = Self::folders(&fine, screen);
        let rest = Self::rest(odd.len() - shown.len(), "file", screen);
        let files = self.table(shown, screen).map(|table| table + &rest);
        folders.into_iter().chain(files).collect()
    }

    fn table(&self, files: &[&FileReport], screen: &Screen) -> Option<String> {
        let rows: Vec<Row> = files.iter().map(|file| Row::of(file, self.first, self.site)).collect();
        (!rows.is_empty()).then(|| Row::table(rows, screen))
    }

    /// Whether a file is where its name says it goes.
    fn fine(file: &FileReport) -> bool {
        matches!(file.fate, Fate::Published(..) | Fate::Used(_) | Fate::Private | Fate::Shut(..))
    }

    /// A row for each folder at the top of the folder, with what is in it; `None` when all is in one, which the
    /// sum has said.
    fn folders(files: &[&FileReport], screen: &Screen) -> Option<String> {
        let mut folders: BTreeMap<Option<&str>, Vec<&FileReport>> = BTreeMap::new();
        for file in files {
            folders.entry(Self::folder(&file.name)).or_default().push(file);
        }
        if folders.len() < 2 {
            return None;
        }
        let most = if folders.len() == Self::MOST + 1 { folders.len() } else { Self::MOST };
        let rows = folders.iter().take(most).map(|(folder, files)| {
            let sum = Sum::of(files.iter().copied(), 0).files();
            Row::folder(folder.map_or_else(|| "./".to_owned(), |folder| format!("{folder}/")), sum)
        });
        let rows: Vec<Row> = rows.collect();
        let left = folders.len() - rows.len();
        Some(Row::table(rows, screen) + &Self::rest(left, "folder", screen))
    }

    /// The first folder of a file's path; `None` when it is in none.
    fn folder(name: &Name) -> Option<&str> {
        match name {
            Name::Path(path) if path.depth() > 0 => path.parts().next(),
            _ => None,
        }
    }

    fn rest(left: usize, what: &str, screen: &Screen) -> String {
        if left == 0 {
            return String::new();
        }
        format!("  {}\n", screen.tint(Tone::Quiet, &format!("and {}", Sum::many(left, &format!("more {what}")))))
    }
}
