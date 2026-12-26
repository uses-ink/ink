use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::io::{self, ErrorKind};

use camino::{Utf8Path, Utf8PathBuf};

use super::contents::Contents;

/// The folders a writer's files were in before the one [`Past`](super::Past) keeps, each under a number that is higher the later it
/// came. Like that one they are links to the same files, so only what is in the folder no more takes room.
#[derive(Debug)]
pub struct Older(Utf8PathBuf);

impl Older {
    pub fn at(folder: Utf8PathBuf) -> Self {
        Self(folder)
    }

    /// Each, the latest first.
    pub fn all(&self) -> io::Result<Vec<Utf8PathBuf>> {
        let mut numbers = self.numbers()?;
        numbers.sort_unstable_by_key(|number| Reverse(*number));
        Ok(numbers.into_iter().map(|number| self.0.join(number.to_string())).collect())
    }

    fn numbers(&self) -> io::Result<Vec<u64>> {
        let entries = match std::fs::read_dir(&self.0) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries?,
        };
        entries.filter_map(|entry| entry.map(|entry| entry.file_name().to_str()?.parse().ok()).transpose()).collect()
    }

    /// Moves a folder here, as the latest, and says where it is now.
    pub fn add(&self, folder: &Utf8Path) -> io::Result<Utf8PathBuf> {
        std::fs::create_dir_all(&self.0)?;
        let next = self.numbers()?.into_iter().max().map_or(0, |last| last + 1);
        let to = self.0.join(next.to_string());
        std::fs::rename(folder, &to)?;
        Ok(to)
    }

    /// Deletes one of them, or the folder that is kept: a stop on the way leaves none with half of its files.
    pub fn discard(&self, folder: &Utf8Path) -> io::Result<()> {
        std::fs::create_dir_all(&self.0)?;
        self.mend()?;
        std::fs::rename(folder, self.gone())?;
        self.mend()
    }

    /// Deletes what is left of one that was on its way out.
    pub fn mend(&self) -> io::Result<()> {
        match std::fs::remove_dir_all(self.gone()) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// No number, so it is none of them.
    fn gone(&self) -> Utf8PathBuf {
        self.0.join("gone")
    }

    /// Deletes the oldest until there are no more than `most`, and until what only they hold, and none of the `later` ones,
    /// takes no more than so many `bytes`.
    pub fn trim(&self, later: &[&Utf8Path], most: usize, bytes: u64) -> io::Result<()> {
        let mut seen = BTreeSet::new();
        for folder in later {
            seen.extend(Contents::of(folder)?.files.into_values().map(|file| file.id));
        }
        let mut left = bytes;
        let mut over = false;
        for (at, folder) in self.all()?.into_iter().enumerate() {
            if !over {
                let own = Contents::of(&folder)?.files.into_values().filter(|file| seen.insert(file.id));
                let own: u64 = own.map(|file| file.bytes).sum();
                over = at >= most || own > left;
                left = left.saturating_sub(own);
            }
            if over {
                self.discard(&folder)?;
            }
        }
        Ok(())
    }
}
