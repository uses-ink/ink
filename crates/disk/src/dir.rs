mod earlier;
mod held;
pub(crate) mod mark;
mod squeeze;
mod swap;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::fs::File;
use std::io::Write as _;

use camino::{Utf8Path, Utf8PathBuf};
use exn::ResultExt;
use model::{Artifact, Artifacts, Codec, Hash, Route};
use rayon::prelude::*;

use crate::error::Error;
use crate::whole;
use earlier::Earlier;
use held::Held;
use mark::{Entry, Mark};
pub use squeeze::Squeeze;
use squeeze::Squeezer;

/// A folder the site is written to whole, then swapped in, with compressed copies of its text files.
///
/// It refuses to replace a folder that holds a file no earlier ink build wrote, so a mistyped `-o ~` cannot empty a
/// home. Empty folders are no loss, and go.
#[derive(Debug)]
pub struct Dir {
    root: Utf8PathBuf,
    /// The folder the site is built from, if from one.
    source: Option<Utf8PathBuf>,
    squeeze: Squeeze,
}

impl Dir {
    /// The folder at `root` for a site built from `source`, compressed as `squeeze` says. It refuses to replace a folder that holds `source`: swapping it out
    /// would delete what the site was built from.
    #[must_use]
    pub fn new(root: impl Into<Utf8PathBuf>, source: impl Into<Utf8PathBuf>, squeeze: Squeeze) -> Self {
        Self { source: Some(source.into()), ..Self::alone(root, squeeze) }
    }

    /// The same for a site built from no folder at all.
    #[must_use]
    pub fn alone(root: impl Into<Utf8PathBuf>, squeeze: Squeeze) -> Self {
        Self { root: root.into(), source: None, squeeze }
    }

    /// Makes the folders in `next` that these files go to.
    fn folders<'a>(next: &Utf8Path, routes: impl Iterator<Item = &'a Route>) -> exn::Result<(), Error> {
        let mut folders = BTreeSet::new();
        for route in routes {
            let mut folder = route.output().parent();
            while let Some(inner) = folder.filter(|folder| !folders.contains(folder)) {
                folder = inner.parent();
                folders.insert(inner);
            }
        }
        // A folder is less than those in it.
        for folder in folders {
            let path = next.join(folder.as_str());
            std::fs::create_dir(&path).or_raise(|| Error::Write { path })?;
        }
        Ok(())
    }

    /// Puts a file and its copies in `next`, those of the `earlier` site if they are the same, and says how many bytes
    /// the copies have.
    fn write(
        squeezer: &mut Squeezer,
        next: &Utf8Path,
        route: &Route,
        artifact: &Artifact,
        hash: Hash,
        earlier: Option<&Earlier>,
    ) -> exn::Result<u64, Error> {
        let file = route.output();
        let path = next.join(file.as_str());
        let failed = || Error::Write { path: path.clone() };
        if let Some(copies) = earlier.and_then(|earlier| earlier.link(next, route, artifact, hash)) {
            return Ok(copies);
        }
        // Never into a file that is there: it may be one of the live site's.
        let fresh = |path: &Utf8Path, bytes: &[u8]| File::create_new(path)?.write_all(bytes);
        fresh(&path, &artifact.bytes).or_raise(failed)?;
        let mut copies = 0;
        for &codec in Codec::of(artifact.media) {
            let copy = squeezer.copy(codec, &artifact.bytes).or_raise(failed)?;
            fresh(&next.join(codec.copy(&file).as_str()), &copy).or_raise(failed)?;
            copies += u64::try_from(copy.len()).or_raise(failed)?;
        }
        Ok(copies)
    }
}

impl Dir {
    /// Puts a whole site's files in the place of the site there; one it cannot put there whole leaves that site
    /// as it was. Gives back why the old site could not be deleted, when it could not.
    ///
    /// # Errors
    /// When the folder is not ink's to replace, or a file cannot be written.
    pub fn take(&self, artifacts: &Artifacts) -> exn::Result<Option<exn::Exn<Error>>, Error> {
        // Through any link, so a linked output folder has its target replaced and stays a link.
        let root = Self::resolved(&self.root);
        if let Some(source) = self.source.as_ref().filter(|source| Self::resolved(source).starts_with(&root)) {
            exn::bail!(Error::Holds { path: self.root.clone(), folder: source.clone() });
        }
        let name = root.file_name().ok_or_else(|| Error::Place { path: root.to_string() })?;
        let named = |suffix: &str| root.with_file_name(format!(".{name}.{suffix}"));
        let (next, old) = (named("next"), named("old"));
        let _folder = Self::lock(&root)?;
        if root.is_file() {
            exn::bail!(Error::File { path: self.root.clone() });
        }
        if root.is_symlink() {
            exn::bail!(Error::Link { path: self.root.clone() });
        }
        // A build stopped halfway through a two-step swap left the live site there.
        // With a file of somebody's put beside it too: it is still the live site, and the build then names the file.
        if !root.exists() && (old.join(Mark::NAME).is_file() || old.exists() && Held::at(&old)?.is_ok()) {
            std::fs::rename(&old, &root).or_raise(|| Error::Write { path: root.clone() })?;
        }
        let held = Held::at(&root)?.map_err(|file| Error::Foreign { path: self.root.clone(), file })?;
        Held::clear(&next)?;
        Held::clear(&old)?;
        let files: Vec<_> = artifacts.iter().collect();
        let entries = files.par_iter().map(|(route, artifact)| {
            let hash = Hash::of(&artifact.bytes);
            let entry = Entry { media: artifact.media, keep: artifact.keep, hash, copies: 0 };
            ((*route).clone(), entry)
        });
        let mut mark = Mark::new(entries.collect());
        let squeeze = self.squeeze.digest();
        let earlier = Earlier::of(&root, held, squeeze);
        if earlier.as_ref().is_some_and(|earlier| earlier.is(&mark.files, artifacts)) {
            return Ok(None);
        }
        std::fs::create_dir(&next).or_raise(|| Error::Write { path: next.clone() })?;
        // Before any file it lists: a build that is stopped halfway leaves a folder the next one knows for ink's. Folders
        // alone are nobody's loss.
        let (marked, made) = rayon::join(|| mark.put(&next), || Self::folders(&next, mark.files.keys()));
        marked.and(made)?;
        let files = mark.files.par_iter_mut();
        files.try_for_each_init(
            || self.squeeze.ready(),
            |squeezer, (route, entry)| {
                let Some(artifact) = artifacts.get(route) else { return Ok(()) };
                entry.copies = Self::write(squeezer, &next, route, artifact, entry.hash, earlier.as_ref())?;
                Ok::<_, exn::Exn<Error>>(())
            },
        )?;
        // After every file it lists: now the next build may use them.
        mark.squeeze = Some(squeeze);
        mark.put(&next)?;
        whole::swap(&root, &next, &old)?;
        Ok(Held::clear(&next).err().map(|left| left.raise(Error::Old { path: next })))
    }
}
