use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io;
use std::os::unix::fs::{FileExt as _, MetadataExt as _};

use camino::{Utf8Path, Utf8PathBuf};
use model::Change;

/// What is in a folder, by where it is in it.
#[derive(Debug, PartialEq, Eq)]
pub struct Contents {
    pub files: BTreeMap<Utf8PathBuf, Known>,
    folders: BTreeSet<Utf8PathBuf>,
}

/// What tells a file from another without reading it: one that is changed is another file under the same name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Known {
    /// The disk it is on, and its number there.
    pub id: (u64, u64),
    pub bytes: u64,
}

/// Whether two files of this length hold the same bytes.
pub fn alike(one: &File, other: &File, bytes: u64) -> io::Result<bool> {
    const PIECE: usize = 16 << 10;
    let (mut ours, mut theirs) = ([0; PIECE], [0; PIECE]);
    let mut at = 0;
    while at < bytes {
        let left = usize::try_from(bytes - at).unwrap_or(usize::MAX).min(PIECE);
        let (Some(ours), Some(theirs)) = (ours.get_mut(..left), theirs.get_mut(..left)) else { return Ok(false) };
        one.read_exact_at(ours, at)?;
        other.read_exact_at(theirs, at)?;
        if ours != theirs {
            return Ok(false);
        }
        at += left as u64;
    }
    Ok(true)
}

impl Contents {
    pub fn of(folder: &Utf8Path) -> io::Result<Self> {
        let (mut files, mut folders, mut left) = (BTreeMap::new(), BTreeSet::new(), vec![Utf8PathBuf::new()]);
        while let Some(inside) = left.pop() {
            for entry in folder.join(&inside).read_dir_utf8()? {
                let entry = entry?;
                let place = inside.join(entry.file_name());
                if entry.file_type()?.is_dir() {
                    folders.insert(place.clone());
                    left.push(place);
                } else {
                    let file = entry.metadata()?;
                    files.insert(place, Known { id: (file.dev(), file.ino()), bytes: file.len() });
                }
            }
        }
        Ok(Self { files, folders })
    }

    /// Whether two folders hold the same, by the bytes of files where all else is equal.
    pub fn same(one: &Utf8Path, other: &Utf8Path) -> io::Result<bool> {
        let (ours, theirs) = (Self::of(one)?, Self::of(other)?);
        if ours.folders != theirs.folders || ours.files.len() != theirs.files.len() {
            return Ok(false);
        }
        let mut read = Vec::new();
        for ((place, file), (there, known)) in ours.files.iter().zip(&theirs.files) {
            if place != there || file.bytes != known.bytes {
                return Ok(false);
            }
            if file != known {
                read.push((place, file.bytes));
            }
        }
        for (place, bytes) in read {
            let [one, other] = [one, other].map(|folder| folder.join(place));
            // A link may lead anywhere, and is not read.
            if ![&one, &other].into_iter().all(|path| path.symlink_metadata().is_ok_and(|file| file.is_file()))
                || !alike(&File::open(one)?, &File::open(other)?, bytes)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// What became of the files of `old` to be these.
    pub fn since(&self, old: &Self) -> Vec<(Change, Utf8PathBuf)> {
        let gone =
            old.files.keys().filter(|place| !self.files.contains_key(*place)).map(|place| (Change::Removed, place));
        let here = self.files.iter().filter_map(|(place, file)| match old.files.get(place) {
            None => Some((Change::New, place)),
            Some(before) => (before != file).then_some((Change::Changed, place)),
        });
        here.chain(gone).map(|(change, place)| (change, place.clone())).collect()
    }
}
