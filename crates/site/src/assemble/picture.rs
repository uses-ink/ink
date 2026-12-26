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

use model::{Diagnostic, Holder, Kind, Media, Path, Picture, Problem, Report, Route, Variant, Want};
use rayon::prelude::*;
use store::{Shelf, Store};

use super::found::Sent;
use super::outputs::Outputs;
use super::shown::{Homes, fate, held, several};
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
        pictures: Vec<(Sent<'_>, Homes)>,
        outputs: &mut Outputs,
        (kept, mut known): (&Shelf<S>, Option<&mut Pictures>),
        report: &mut Report,
    ) -> Gallery {
        let mut taken = Vec::new();
        for (sent, homes) in pictures {
            let by = Holder::File(sent.path.clone());
            let take = |home: &Option<Route>| {
                outputs.take(&held(home.as_ref(), &Route::kept(sent.path)), sent.media, by.clone())
            };
            match homes.iter().try_for_each(take) {
                Ok(()) => taken.push((sent, homes)),
                Err(refused) => {
                    report.leave(sent.path, refused.into(), Vec::new());
                }
            }
        }
        if let Some(known) = known.as_deref_mut() {
            known.begin(self.shrink);
        }
        let last = known.as_deref();
        let opened: Vec<Opened<'_>> = taken.par_iter().map(|(sent, _)| self.known(sent.blob, last, kept)).collect();
        let mut gallery = Gallery::default();
        let served = if self.shrink.later {
            let files = taken.iter().map(|(sent, _)| sent.path);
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
        let (mut whole, mut homed) = (BTreeMap::new(), Vec::new());
        for ((sent, homes), served) in taken.into_iter().zip(served) {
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
            let placeless = |width| Diagnostic::from(Problem::PictureCopy(width));
            let mut variants = Vec::new();
            let mut notes: Vec<_> =
                lost.map(|name| Diagnostic::from(Problem::PicturePart { name })).into_iter().collect();
            for (width, bytes) in copies {
                let by = Holder::File(sent.path.clone());
                let free = self.route(sent.path, width, Media::Avif).filter(|route| {
                    let take =
                        |home: &Option<Route>| outputs.take(&held(home.as_ref(), route), Media::Avif, by.clone());
                    homes.iter().try_for_each(take).is_ok()
                });
                match free {
                    Some(route) => variants.push(Variant { route, width, media: Media::Avif, bytes }),
                    None => notes.push(placeless(width)),
                }
            }
            let public = Route::kept(sent.path);
            notes.extend(several(&homes));
            report.add(sent.path, fate(Kind::Picture, &homes, &public), notes);
            for home in homes {
                let at = |route: &Route| held(home.as_ref(), route);
                let variants = variants.iter().map(|copy| Variant { route: at(&copy.route), ..copy.clone() }).collect();
                let (route, source, bytes) = (at(&public), sent.path.clone(), bytes.clone());
                let (dark, shut) = (None, home.is_some());
                gallery.pictures.push(Picture {
                    route,
                    media,
                    bytes,
                    source,
                    size,
                    tint,
                    variants,
                    mailed: None,
                    dark,
                    shut,
                });
                homed.push(home);
            }
        }
        if let Some(known) = known {
            known.end(whole);
        }
        twin::pair(&mut gallery.pictures, &homed);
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
