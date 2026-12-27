//! Which files a text may name that ink could not read, reads only in part, or never shows.

mod folders;
mod letters;

use std::collections::{BTreeMap, BTreeSet};

use aho_corasick::AhoCorasick;
use model::{Path, composed};

use folders::{Folders, Named};
use letters::Letters;

/// Such a text.
#[derive(Debug, Clone, Copy)]
pub struct Raw<'t> {
    /// The file it is.
    pub path: &'t Path,
    /// What is in it.
    pub bytes: &'t [u8],
}

/// What to look for, and the files each stands for.
struct Names<'a> {
    each: Vec<Sought<'a>>,
    all: AhoCorasick,
    /// Of each file whose name has letters beyond ASCII, what there is between those, by its number in `pieces`: all that is
    /// sure to be in a text of which nobody knows how it writes them.
    parts: Vec<(&'a Path, Vec<usize>)>,
    pieces: AhoCorasick,
}

/// A name, alone or after the folder it is in, one letter for a small one and a large one: not every system tells them apart.
struct Sought<'a> {
    /// How long it is without the folder.
    alone: usize,
    whole: bool,
    files: Vec<&'a Path>,
}

impl Raw<'_> {
    /// Those of `files` that one of these texts may name; rather one too many than one too few.
    pub fn named<'a>(texts: &[Self], files: &[&'a Path]) -> BTreeSet<&'a Path> {
        if texts.is_empty() {
            return BTreeSet::new();
        }
        // A folder has no more names than can be looked for at once; else they all may be meant.
        let Some(names) = Names::of(files) else { return files.iter().copied().collect() };
        let folders = Folders::of(files);
        let (mut may, mut shown) = (BTreeSet::new(), Named::default());
        for text in texts {
            let letters = Letters::of(text.bytes);
            may.extend(names.within(&letters));
            folders.read(text.path, &letters, &mut shown);
        }
        may.extend(folders.files(&shown));
        may
    }

    /// The one way to write what is written in many.
    fn fold(text: &str) -> String {
        composed(&text.to_lowercase()).into_owned()
    }
}

impl<'a> Names<'a> {
    fn of(files: &[&'a Path]) -> Option<Self> {
        let mut by: BTreeMap<String, Sought<'a>> = BTreeMap::new();
        let (mut parts, mut pieces) = (Vec::new(), BTreeMap::<String, usize>::new());
        for path in files {
            let name = Raw::fold(path.name());
            let folder = path.parent().map(|folder| format!("{}/{name}", Raw::fold(folder.name())));
            for (written, whole) in folder.map(|written| (written, true)).into_iter().chain([(name.clone(), false)]) {
                let new = || Sought { alone: name.len(), whole, files: Vec::new() };
                by.entry(written).or_insert_with(new).files.push(path);
            }
            if !name.is_ascii() {
                let plain =
                    name.split(|letter: char| !letter.is_ascii_alphanumeric()).filter(|piece| !piece.is_empty());
                let number = |piece: &str| {
                    let next = pieces.len();
                    *pieces.entry(piece.to_owned()).or_insert(next)
                };
                parts.push((*path, plain.map(number).collect()));
            }
        }
        let mut pieces: Vec<(String, usize)> = pieces.into_iter().collect();
        pieces.sort_unstable_by_key(|(_, number)| *number);
        let pieces = AhoCorasick::new(pieces.iter().map(|(piece, _)| piece)).ok()?;
        Some(Self { all: AhoCorasick::new(by.keys()).ok()?, each: by.into_values().collect(), parts, pieces })
    }

    /// Those that this text may name.
    fn within(&self, letters: &Letters) -> BTreeSet<&'a Path> {
        let mut seen = vec![false; self.each.len()];
        let mut there = vec![false; self.pieces.patterns_len()];
        for form in &letters.forms {
            let form = Raw::fold(form);
            // Of those that end at one place the longest comes first, so a name after its folder comes before it alone.
            let mut last = None;
            for found in self.all.find_overlapping_iter(&form) {
                let Some(name) = self.each.get(found.pattern().as_usize()) else { continue };
                let longer = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
                let inside = form.get(..found.start()).is_some_and(|before| before.ends_with(longer))
                    || form
                        .get(found.end()..)
                        .is_some_and(|after| after.starts_with(|next: char| next.is_ascii_alphanumeric()));
                let here = Some((found.end(), name.alone));
                if inside || !name.whole && last == here {
                    continue;
                }
                if name.whole && letters.sure {
                    last = here;
                }
                if let Some(seen) = seen.get_mut(found.pattern().as_usize()) {
                    *seen = true;
                }
            }
            if !letters.sure {
                for found in self.pieces.find_overlapping_iter(&form) {
                    if let Some(there) = there.get_mut(found.pattern().as_usize()) {
                        *there = true;
                    }
                }
            }
        }
        let named =
            self.each.iter().zip(seen).filter(|(_, seen)| *seen).flat_map(|(name, _)| name.files.iter().copied());
        let pieced = |parts: &[usize]| parts.iter().all(|part| there.get(*part) == Some(&true));
        let pieced = self.parts.iter().filter(|(_, parts)| !letters.sure && pieced(parts)).map(|(path, _)| *path);
        named.chain(pieced).collect()
    }
}

#[cfg(test)]
mod tests;
