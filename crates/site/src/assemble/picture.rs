mod copy;
mod known;
mod later;
mod mail;
mod mean;
mod metadata;
mod photo;
mod sniff;
#[cfg(test)]
mod tests;
mod twin;
mod verdict;
mod work;

use std::collections::{BTreeMap, BTreeSet};

use model::{Diagnostic, Fate, Holder, Kind, Mailed, Media, Path, Picture, Problem, Report, Route, Variant, Want};
use rayon::prelude::*;
use store::{Shelf, Store};

use super::found::Sent;
use super::outputs::Outputs;
use crate::host::Shrink;
use crate::scan::Blob;
pub use known::Pictures;
pub use mail::Mail;
use work::{Opened, Served, Work};

/// Pictures read for their size and shrunk into AVIF copies for narrow screens, all in parallel.
pub struct Shrinking<'a> {
    /// How to shrink.
    pub shrink: &'a Shrink,
    /// Every path sent, so a copy never takes the name of a file the writer sent.
    pub sent: &'a BTreeSet<Path>,
}

/// The pictures of a site.
#[derive(Default)]
pub struct Gallery {
    /// Those that are served.
    pub pictures: Vec<Picture>,
    /// Those of them whose copies are left for later.
    pub wants: BTreeMap<Path, Want>,
}

impl Shrinking<'_> {
    /// Takes the address of every picture, then of the copies made of it, reusing those in the cache. One whose
    /// address is held, or that is not safe to serve, is left out. No more is decoded at once than the host's
    /// memory budget.
    pub fn place<S: Store>(
        &self,
        pictures: Vec<Sent<'_>>,
        outputs: &mut Outputs,
        (kept, mut known): (&Shelf<S>, Option<&mut Pictures>),
        report: &mut Report,
    ) -> Gallery {
        let mut held = Vec::new();
        for sent in pictures {
            let route = Route::kept(sent.path);
            match outputs.take(&route, sent.media, Holder::File(sent.path.clone())) {
                Ok(()) => held.push((sent, route)),
                Err(refused) => {
                    report.leave(sent.path, refused.into(), Vec::new());
                }
            }
        }
        if let Some(known) = known.as_deref_mut() {
            known.begin(self.shrink);
        }
        let last = known.as_deref();
        let opened: Vec<Opened<'_>> = held.par_iter().map(|(sent, _)| self.known(sent.blob, last, kept)).collect();
        let mut gallery = Gallery::default();
        let served = if self.shrink.later {
            let files = held.iter().map(|(sent, _)| sent.path);
            files
                .zip(opened)
                .map(|(file, opened)| {
                    opened.map(|(served, work)| {
                        let want = |work: Work<'_>| Want {
                            file: file.clone(),
                            cost: work.cost(),
                            card: None,
                            smaller: true,
                            mailed: false,
                        };
                        gallery.wants.extend(work.map(|work| (file.clone(), want(work))));
                        served
                    })
                })
                .collect()
        } else {
            self.finished(opened, kept)
        };
        let mut whole = BTreeMap::new();
        for ((sent, route), served) in held.into_iter().zip(served) {
            let Served { media, bytes, size, tint, copies, lost } = match served {
                Ok(served) => {
                    if known.is_some() && !gallery.wants.contains_key(sent.path) {
                        whole.insert(sent.blob.hash, served.clone());
                    }
                    served
                }
                Err(problem) => {
                    report.leave(sent.path, problem, Vec::new());
                    continue;
                }
            };
            let placeless = |width| Diagnostic::from(Problem::PictureCopy { width });
            let mut variants = Vec::new();
            let mut notes: Vec<_> =
                lost.map(|name| Diagnostic::from(Problem::PicturePart { name })).into_iter().collect();
            for (width, bytes) in copies {
                let free = self
                    .route(sent.path, width, Media::Avif)
                    .filter(|route| outputs.take(route, Media::Avif, Holder::File(sent.path.clone())).is_ok());
                match free {
                    Some(route) => variants.push(Variant { route, width, media: Media::Avif, bytes }),
                    None => notes.push(placeless(width)),
                }
            }
            report.add(sent.path, Fate::Published(Kind::Picture, route.clone()), notes);
            let (source, dark) = (sent.path.clone(), None);
            gallery.pictures.push(Picture {
                route,
                media,
                bytes,
                source,
                size,
                tint,
                variants,
                mailed: Mailed::Sent,
                dark,
            });
        }
        if let Some(known) = known {
            known.end(whole);
        }
        twin::pair(&mut gallery.pictures);
        gallery
    }

    /// A picture as the last build served it, or as it is found now.
    fn known<'s, S: Store>(&self, sent: &'s Blob, last: Option<&Pictures>, kept: &Shelf<S>) -> Opened<'s> {
        match last.and_then(|last| last.find(sent.hash)) {
            Some(served) => Ok((served, None)),
            None => self.open(sent, kept),
        }
    }

    /// All of these with their copies, no more of them at once than there is memory for.
    fn finished<S: Store>(&self, opened: Vec<Opened<'_>>, kept: &Shelf<S>) -> Vec<Result<Served, Problem>> {
        let mut served = Vec::with_capacity(opened.len());
        for batch in self.batches(opened, Work::read) {
            served.par_extend(batch.into_par_iter().map(|opened| self.finish(opened?, kept)));
        }
        served
    }
}
