#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::ops::Bound;

use model::{Codec, Holder, Media, Path, Problem, Route};
use strum::VariantArray;

use crate::emit::Reserved;

/// Every file of the site being assembled, compressed copies included, by its path, with what holds
/// it. Whatever wants an address takes it here first, so nothing on a site replaces anything else.
///
/// All that is in a folder is together, since it starts with the path of the folder and a slash.
pub struct Outputs(BTreeMap<Path, Holder>);

/// Why an address cannot be had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// Something has it, or has a file where it needs a folder.
    Taken(Holder),
    /// A part of it is longer than a file's name may be.
    Long(Route),
}

impl Refused {
    /// The problem of an alias, as `written`, that cannot have its address.
    pub fn alias(self, written: &str) -> Problem {
        match self {
            Self::Taken(by) => Problem::AliasTaken { alias: written.to_owned(), by },
            Self::Long(_) => self.into(),
        }
    }
}

impl From<Refused> for Problem {
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::Taken(by) => Self::RouteTaken { by },
            Refused::Long(route) => Self::NameLong(route),
        }
    }
}

impl Outputs {
    /// The longest file name common file systems take, in bytes.
    const LONGEST: usize = 255;
    /// The longest path of a file on the site, in bytes: half of what Linux takes, so the other half is left
    /// for where the site is put.
    const PATH: usize = 2048;

    /// A site holding only what ink itself writes.
    pub fn new() -> Self {
        let mut own = Self(BTreeMap::new());
        for route in Reserved::routes() {
            own.hold(Self::files(route.output(), Codec::VARIANTS), Holder::Ink(route));
        }
        own
    }

    /// Takes the address `route` of a file of this kind for `by`.
    ///
    /// # Errors
    /// When something holds it, one of its compressed copies, or a file where it needs a folder, or when a
    /// file system could not hold it.
    pub fn take(&mut self, route: &Route, media: Media, by: Holder) -> Result<(), Refused> {
        let files = Self::files(route.output(), Codec::of(media));
        if files.iter().any(Self::long) {
            return Err(Refused::Long(route.clone()));
        }
        // Copies are beside their file, so all need the same folders.
        let above = files.first().and_then(|file| self.above(file));
        if let Some(holder) = above.or_else(|| files.iter().find_map(|file| self.holder(file))) {
            return Err(Refused::Taken(holder.clone()));
        }
        self.hold(files, by);
        Ok(())
    }

    /// A file, and its copies.
    fn files(file: Path, codecs: &[Codec]) -> Vec<Path> {
        let mut files: Vec<Path> = codecs.iter().map(|codec| codec.copy(&file)).collect();
        files.push(file);
        files
    }

    fn hold(&mut self, files: Vec<Path>, by: Holder) {
        self.0.extend(files.into_iter().zip(std::iter::repeat(by)));
    }

    fn long(file: &Path) -> bool {
        file.as_str().len() >= Self::PATH || file.parts().any(|part| part.len() > Self::LONGEST)
    }

    /// What is where a file needs a folder.
    fn above(&self, file: &Path) -> Option<&Holder> {
        let text = file.as_str();
        text.match_indices('/').filter_map(|(at, _)| text.get(..at)).find_map(|folder| self.0.get(folder))
    }

    /// What is in the way of a file by its name: one at its path, or one in a folder there.
    fn holder(&self, file: &Path) -> Option<&Holder> {
        let text = file.as_str();
        self.0.get(text).or_else(|| {
            let folder = [text, "/"].concat();
            let (next, by) = self.0.range::<str, _>((Bound::Included(folder.as_str()), Bound::Unbounded)).next()?;
            next.as_str().starts_with(&folder).then_some(by)
        })
    }
}
