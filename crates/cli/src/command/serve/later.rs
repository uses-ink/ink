use std::collections::BTreeSet;
use std::sync::mpsc::{Sender, channel};

use exn::ResultExt as _;
use model::Hash;
use site::Blob;
use store::{Disk, Shelf};

use crate::command::Source;
use crate::command::source::Made;
use crate::error::Error;

/// Makes the smaller copies of pictures while the preview shows them as they are: one takes seconds.
pub struct Later {
    pictures: Sender<Vec<(Blob, bool)>>,
    /// Those it had, for nothing comes of trying again when they could not be kept.
    had: BTreeSet<(Hash, bool)>,
}

impl Later {
    /// Puts them into `kept`, and calls `made` each time all there were are done.
    pub fn new(source: Source, kept: Shelf<Disk>, made: impl Fn() + Send + 'static) -> exn::Result<Self, Error> {
        // Threads of its own, for a build would wait for those that are at a picture.
        let cores = rayon::current_num_threads().div_ceil(2);
        let threads = rayon::ThreadPoolBuilder::new().num_threads(cores).build().or_raise(|| Error::Threads)?;
        let (pictures, coming) = channel::<Vec<(Blob, bool)>>();
        std::thread::spawn(move || {
            while let Ok(pictures) = coming.recv() {
                threads.install(|| source.copy(&pictures, &kept));
                made();
            }
        });
        Ok(Self { pictures, had: BTreeSet::new() })
    }

    /// Has those made that a build left.
    pub fn make(&mut self, made: &Made) {
        let new = made.left().filter(|(picture, mailed)| self.had.insert((picture.hash, *mailed)));
        let new: Vec<_> = new.map(|(picture, mailed)| (picture.clone(), mailed)).collect();
        if !new.is_empty() {
            // It stops with the preview.
            let _ = self.pictures.send(new);
        }
    }
}
