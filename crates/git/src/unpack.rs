mod objects;
mod tree;

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Seek as _, Write};
use std::sync::atomic::AtomicBool;

use camino::Utf8PathBuf;
use exn::{Frame, ResultExt};
use gix_hash::ObjectId;
use gix_pack::Bundle;
use gix_pack::bundle::write::Options;
use gix_pack::data::Version;
use gix_pack::data::input::{BytesToEntriesIter, EntriesToBytesIter, EntryDataMode, Mode};
use gix_utils::progress::Discard;

use crate::HASH;
use crate::error::{Error, Refusal, Result};
use crate::note::Left;
use crate::step::Step;
use objects::Objects;
use tree::{Entry, Kind, Tree};

/// Reads a push, which anyone may have packed: a small one can ask for any amount of memory and time. So it is run
/// in a process that has little of either, and can reach nothing but this.
#[derive(Debug, Clone)]
pub struct Unpack {
    /// The objects ink has.
    pub objects: Utf8PathBuf,
    /// Where the pack is put.
    pub incoming: Utf8PathBuf,
    /// The commit pushed.
    pub tip: ObjectId,
    /// The one the folder holds now.
    pub old: Option<ObjectId>,
    /// The most files and folders a commit may hold.
    pub files: usize,
    /// The most bytes of a file that is kept.
    pub file_bytes: u64,
}

impl Unpack {
    /// What a pointer of Git LFS starts with, and what it has fewer bytes than, by its specification.
    const LFS: &[u8] = b"version https://git-lfs.github.com/spec/";
    const POINTER: u64 = 1024;

    /// Reads a pack `from` a client and says `to` the server what to do to its folder. It says when the pack is there,
    /// and goes on once `from` ends: to wait for a slow client costs nothing, and to read what they packed does.
    ///
    /// # Errors
    /// When the disk or the server fails. What is wrong with the push is not an error, but said.
    pub fn run(&self, from: &mut dyn BufRead, to: &mut impl Write) -> Result<()> {
        if let Err(error) = self.steps(from, to) {
            let why = match &*error {
                Error::Refused(why) => why,
                _ if Self::short(error.frame()) => &Refusal::Short,
                _ => return Err(error),
            };
            let from = error.frame().children().first().map(ToString::to_string);
            Step::Refused { why: why.clone(), from }.write(to, b"").or_raise(|| Error::Gone)?;
        }
        to.flush().or_raise(|| Error::Gone)
    }

    fn steps(&self, from: &mut dyn BufRead, to: &mut impl Write) -> Result<()> {
        let pack = self.receive(from)?;
        Step::Whole.write(to, b"").and_then(|()| to.flush()).or_raise(|| Error::Gone)?;
        std::io::copy(from, &mut std::io::sink()).or_raise(|| Error::Gone)?;
        self.index(&mut BufReader::new(pack))?;
        let objects = Objects::open([&self.objects, &self.incoming])?;
        // All of it is looked at before the first step is said, so a push is refused whole or not at all.
        let new = Tree::read(&objects, self.tip, self.files)?;
        let old = self.old.map(|old| Tree::read(&objects, old, usize::MAX)).transpose()?;
        let known: BTreeSet<&[u8]> = new.files().map(|entry| &*entry.name).collect();
        for gone in old.iter().flat_map(Tree::files).filter(|entry| !known.contains(&*entry.name)) {
            // One that is longer was never kept.
            if gone.name.len() <= Step::NAME
                && let Ok(name) = String::from_utf8(gone.name.clone())
            {
                Step::Gone { name }.write(to, b"").or_raise(|| Error::Gone)?;
            }
        }
        for entry in &new.entries {
            let (step, bytes) = self.step(&objects, entry)?;
            step.write(to, &bytes).or_raise(|| Error::Gone)?;
        }
        Step::End.write(to, b"").or_raise(|| Error::Gone)
    }

    fn step(&self, objects: &Objects, entry: &Entry) -> Result<(Step, Vec<u8>)> {
        let left = |why| {
            let name = entry.name.get(..Step::NAME).unwrap_or(&entry.name);
            let name = String::from_utf8_lossy(name).into_owned();
            Ok((Step::Left { name, why }, Vec::new()))
        };
        if entry.name.len() > Step::NAME {
            return left(Left::Long);
        }
        let bytes = match entry.kind {
            Kind::Link => return left(Left::Link),
            Kind::Module => return left(Left::Module),
            Kind::File { bytes } if bytes > self.file_bytes => return left(Left::Big { limit: self.file_bytes }),
            Kind::File { bytes } => bytes,
        };
        let Ok(name) = String::from_utf8(entry.name.clone()) else { return left(Left::Name) };
        let file = objects.file(entry.id)?;
        if bytes < Self::POINTER && file.starts_with(Self::LFS) {
            return left(Left::Lfs);
        }
        Ok((Step::File { name, bytes: file.len() as u64 }, file))
    }

    /// Whether the system said that there is no more room.
    fn full(kind: ErrorKind) -> bool {
        matches!(kind, ErrorKind::StorageFull | ErrorKind::QuotaExceeded)
    }

    /// Whether it did so of this, or of what it came from.
    fn short(frame: &Frame) -> bool {
        let kind = frame.error().downcast_ref::<std::io::Error>().map(std::io::Error::kind);
        kind.is_some_and(Self::full) || frame.children().iter().any(Self::short)
    }

    fn wrong(error: gix_error::Error) -> exn::Exn<Error> {
        let kind = |error: &(dyn std::error::Error + 'static)| Some(error.downcast_ref::<std::io::Error>()?.kind());
        let short = error.iter_errors().filter_map(kind).any(Self::full);
        exn::Exn::new(error).raise(Error::Refused(if short { Refusal::Short } else { Refusal::Pack }))
    }

    /// Takes in the pack, object by object as each comes, into a file that has no name and goes with this process.
    fn receive(&self, from: &mut dyn BufRead) -> Result<File> {
        let file = tempfile::tempfile_in(&self.incoming).or_raise(|| Error::Repo)?;
        let mut pack = file.try_clone().or_raise(|| Error::Repo)?;
        let objects = BytesToEntriesIter::new_from_header(from, Mode::Verify, EntryDataMode::Keep, HASH);
        for object in EntriesToBytesIter::new(objects.map_err(Self::wrong)?, file, Version::V2, HASH) {
            object.map_err(Self::wrong)?;
        }
        pack.rewind().or_raise(|| Error::Repo)?;
        Ok(pack)
    }

    /// Writes the pack and an index of it, having checked that every object is what its name says.
    fn index(&self, from: &mut dyn BufRead) -> Result<()> {
        let folder = self.incoming.join("pack");
        let options = Options { thread_limit: Some(1), ..Options::default() };
        let never = AtomicBool::new(false);
        let folder = Some(folder.as_std_path());
        let pack =
            Bundle::write_to_directory(from, folder, &mut Discard, &never, None::<gix_odb::Handle>, HASH, options);
        let pack = pack.map_err(Self::wrong)?;
        // It only guards the pack from a `git gc`, which nobody runs on what is not settled.
        let mut spare = vec![pack.keep_path];
        if pack.index.num_objects == 0 {
            spare.extend([pack.index_path, pack.data_path]);
        }
        spare.iter().flatten().try_for_each(std::fs::remove_file).or_raise(|| Error::Repo)
    }
}
