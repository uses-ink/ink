use std::collections::BTreeSet;

use model::Reason;
use rayon::prelude::*;
use store::{Shelf, Store};

use super::Shrinking;
use super::photo::Photo;
use crate::host::Shrink;
use crate::scan::Blob;

impl Shrink {
    /// Makes the copies of these pictures that `kept` does not have, for the next build. One that cannot be read is noted
    /// there too, and that build says so.
    pub fn make<S: Store>(&self, pictures: &[Blob], kept: &Shelf<S>) {
        let shrinking = Shrinking { shrink: self, sent: &BTreeSet::new() };
        // What is wrong with one that cannot be opened, each build sees for itself.
        let opened = pictures.par_iter().map(|sent| shrinking.open(sent, kept)).collect();
        drop(shrinking.finished(opened, kept));
    }

    /// Makes the JPEG of each of these for the feed, where one is due and `kept` has none.
    pub fn mail<S: Store>(&self, pictures: &[Blob], kept: &Shelf<S>) {
        let shrinking = Shrinking { shrink: &Self { later: false, ..self.clone() }, sent: &BTreeSet::new() };
        drop(shrinking.mailing(pictures.iter().map(Some).collect(), kept));
    }

    /// Notes that this picture ended whoever read it, so that no other build tries.
    pub fn refuse<S: Store>(&self, picture: &Blob, kept: &Shelf<S>) {
        let problem = Photo::broken(&Reason::of("reading it takes more than it may"));
        drop(Shrinking { shrink: self, sent: &BTreeSet::new() }.refuse(picture.hash, problem, kept));
    }
}
