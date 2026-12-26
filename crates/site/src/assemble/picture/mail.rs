//! How a feed and a link preview show a picture: with a JPEG in place of one that mail programs cannot show or would
//! show wider than it is worth, and in the feed in words where one is too wide and ink can make none. It is so for
//! every post, not only those the feed has now: mails that were sent and readers that took one keep its address.

use std::collections::BTreeSet;
use std::sync::Arc;

use image::RgbaImage;
use model::{Holder, Mailed, Media, Path, Picture, Report, Route, Site, Variant};
use rayon::prelude::*;
use store::{Jpeg, Shelf, Store};

use super::copy::Copy;
use super::photo::{Photo, Reading};
use super::{Shrinking, sniff};
use crate::assemble::outputs::Outputs;
use crate::scan::{Blob, Tree};

/// Says how a feed and a link preview show each of their pictures.
pub struct Mail<'a> {
    pub shrinking: &'a Shrinking<'a>,
    /// The folder, where the pictures are as they were sent.
    pub tree: &'a Tree,
}

/// What there is of one picture's JPEG.
pub(super) enum Found<'a> {
    /// None is due, or none can be made.
    No,
    /// It is this wide.
    Made(u32, Arc<[u8]>),
    /// It is still to be made.
    Due(Box<Due<'a>>),
}

/// One that is to be made.
pub(super) struct Due<'a> {
    photo: Photo<'a>,
    reading: Reading,
    recipe: Jpeg,
}

impl Mail<'_> {
    /// Takes an address for the JPEG of each picture that is due one, and says which are left for later, with the bytes
    /// of memory each takes.
    pub fn place<S: Store>(
        &self,
        site: &mut Site,
        outputs: &mut Outputs,
        kept: &Shelf<S>,
        report: &mut Report,
    ) -> Vec<(Path, u64)> {
        let posts = if site.feed { site.newest() } else { Vec::new() };
        let shown = posts.iter().flat_map(|(_, post)| post.doc.pictures().iter().cloned());
        let previews = site.previews().map(|picture| picture.route.clone());
        let shown: BTreeSet<Route> = shown.chain(previews).collect();
        let pictures: Vec<&Picture> = shown.iter().filter_map(|route| site.pictures.get(route)).collect();
        let sent = pictures.iter().map(|picture| self.tree.get(&picture.source)).collect();
        let made = self.shrinking.mailing(sent, kept);
        let (mut wants, mut mailed) = (Vec::new(), Vec::new());
        // ink measures an AVIF and never decodes it, so it can make no copy of one.
        let widest = self.shrinking.widest();
        for picture in pictures.iter().filter(|picture| picture.media == Media::Avif) {
            if picture.size.zip(widest).is_some_and(|((width, _), widest)| width > widest) {
                mailed.push((picture.route.clone(), Mailed::Words));
            }
        }
        for (picture, made) in pictures.iter().zip(made) {
            match made {
                Found::No => {}
                Found::Due(due) => wants.push((picture.source.clone(), due.reading.cost + due.photo.sent())),
                Found::Made(width, bytes) => {
                    let free = self
                        .shrinking
                        .route(&picture.source, width, Media::Jpeg)
                        .filter(|route| outputs.take(route, Media::Jpeg, Holder::File(picture.source.clone())).is_ok());
                    match free {
                        Some(route) => {
                            let jpeg = Variant { route, width, media: Media::Jpeg, bytes };
                            mailed.push((picture.route.clone(), Mailed::Copy(jpeg)));
                        }
                        None => {
                            if let Some(line) = report.line(&picture.source) {
                                report.note(line, [model::Problem::PictureCopy { width }.into()]);
                            }
                        }
                    }
                }
            }
        }
        for (route, how) in mailed {
            if let Some(picture) = site.pictures.get_mut(&route) {
                picture.mailed = how;
            }
        }
        wants
    }
}

impl Shrinking<'_> {
    /// The width of the widest copy the host makes.
    fn widest(&self) -> Option<u32> {
        self.shrink.widths.iter().map(|width| width.get()).max()
    }

    /// The JPEG of each of these, made now unless the host leaves that for later.
    pub(super) fn mailing<'s, S: Store>(&self, sent: Vec<Option<&'s Blob>>, kept: &Shelf<S>) -> Vec<Found<'s>> {
        let found: Vec<_> =
            sent.into_par_iter().map(|sent| sent.map_or(Found::No, |sent| self.mailable(sent, kept))).collect();
        if self.shrink.later {
            return found;
        }
        let cost = |mailed: &Found<'_>| match mailed {
            Found::Due(due) => due.reading.cost,
            _ => 0,
        };
        let batches = self.batches(found, cost).into_iter();
        batches.flat_map(|batch| batch.into_par_iter().map(|one| self.mailed(one, kept)).collect::<Vec<_>>()).collect()
    }

    /// Reads the header of a picture and looks for the JPEG it is due.
    fn mailable<'s, S: Store>(&self, sent: &'s Blob, kept: &Shelf<S>) -> Found<'s> {
        let Some(media @ (Media::Jpeg | Media::Png | Media::Webp)) = sniff::sniff(&sent.bytes) else {
            return Found::No;
        };
        let Ok(photo) = Photo::open(&sent.bytes, media) else { return Found::No };
        // As wide as the widest of the smaller copies, when it is wider than that.
        let narrowed = self.widest().filter(|widest| *widest < photo.size.0);
        // A JPEG or a PNG that is no wider is shown as it was sent.
        if (narrowed.is_none() && media != Media::Webp) || photo.moves() {
            return Found::No;
        }
        let width = narrowed.unwrap_or(photo.size.0);
        let reading = photo.reading(width);
        if reading.cost > self.shrink.memory || self.verdict(sent.hash, kept).is_some() {
            return Found::No;
        }
        let recipe =
            Jpeg { source: sent.hash, read: reading.size.0, width, quality: self.quality(), most: Copy::HEAVIEST };
        match kept.find(&recipe) {
            Some(bytes) => Found::of(width, bytes),
            None => Found::Due(Box::new(Due { photo, reading, recipe })),
        }
    }

    fn mailed<'s, S: Store>(&self, found: Found<'s>, kept: &Shelf<S>) -> Found<'s> {
        let Found::Due(due) = found else { return found };
        let Due { photo, reading, recipe } = *due;
        // None can be made of one that something shows through, as a JPEG has nothing to show through, or of one that
        // does not read after all. Either is kept empty: it would wait for ever else.
        let opaque = |full: &RgbaImage| full.pixels().all(|pixel| pixel.0[3] == u8::MAX);
        let full = photo.decode(&reading, self.shrink.memory).ok().filter(opaque);
        let jpeg =
            full.and_then(|full| Copy::of(photo.size, recipe.width).jpeg(&full, recipe.quality, recipe.most).ok());
        Found::of(recipe.width, kept.keep(&recipe, jpeg.unwrap_or_default()))
    }

    /// The host's quality, as the JPEG encoder counts it.
    fn quality(&self) -> u8 {
        (1..100).find(|quality| f32::from(*quality) >= self.shrink.quality).unwrap_or(100)
    }
}

impl Found<'_> {
    /// What was kept: nothing, for a picture that something shows through.
    fn of(width: u32, bytes: Arc<[u8]>) -> Self {
        if bytes.is_empty() { Self::No } else { Self::Made(width, bytes) }
    }
}
