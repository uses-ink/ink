use std::collections::BTreeSet;
use std::sync::Arc;

use image::metadata::Orientation;
use model::{Hash, Media, Path, Problem, Route, Tint};
use store::{Avif, Shelf, Store};

use super::Shrinking;
use super::copy::Copy;
use super::mean::Mean;
use super::photo::{Photo, Reading};
use super::{metadata, sniff};
use crate::host::Shrink;
use crate::scan::Blob;

/// A picture fit to serve, wherever it is.
#[derive(Debug, Clone)]
pub struct Served {
    /// What it is, whatever it is called.
    pub(super) media: Media,
    /// Its bytes without metadata.
    pub(super) bytes: Arc<[u8]>,
    /// Its size, unless it is a drawing that does not say.
    pub(super) size: Option<(u32, u32)>,
    /// The colour of its box until it is there.
    pub(super) tint: Option<Tint>,
    /// Its smaller copies, each with its width: all of them or none, for a browser picks from those there are.
    pub(super) copies: Vec<(u32, Arc<[u8]>)>,
    /// The first element of a drawing that is not served.
    pub(super) lost: Option<String>,
}

/// What is still to be made of a picture, which the cache does not have.
pub(super) struct Work<'a> {
    source: Hash,
    photo: Photo<'a>,
    /// How it is read.
    reading: Reading,
    /// Its mean colour, when that is not known.
    mean: Option<store::Mean>,
    /// Its copies.
    wanted: Vec<Avif>,
}

impl Work<'_> {
    /// The most bytes of memory it takes, the picture as sent included.
    pub(super) fn cost(&self) -> u64 {
        self.reading.cost + self.photo.sent()
    }

    /// The most bytes reading it takes, of what is read at all.
    pub(super) fn read(opened: &Opened<'_>) -> u64 {
        match opened {
            Ok((_, Some(work))) => work.reading.cost,
            _ => 0,
        }
    }
}

/// A picture that was read: what is served of it so far, and what is left to do, if anything.
pub(super) type Opened<'a> = Result<(Served, Option<Work<'a>>), Problem>;

impl Shrinking<'_> {
    /// Reads a picture, cleans it, and finds the copies an earlier build made.
    pub(super) fn open<'s, S: Store>(&self, sent: &'s Blob, kept: &Shelf<S>) -> Opened<'s> {
        let bytes = &sent.bytes;
        let media = sniff::sniff(bytes).ok_or_else(|| Photo::broken(&"it is no picture ink serves"))?;
        let served = |size, bytes: Vec<u8>| {
            // Most hold nothing that was to go, and then one copy of it in memory does.
            let bytes = if *bytes == *sent.bytes { Arc::clone(&sent.bytes) } else { bytes.into() };
            Served { media, bytes, size, tint: None, copies: Vec::new(), lost: None }
        };
        let photo = match media {
            Media::Svg => {
                let (clean, lost) = metadata::Svg::drawn(bytes)?;
                return Ok((Served { lost, ..served(metadata::Svg::size(&clean), clean) }, None));
            }
            Media::Avif => {
                let size = self.measured(bytes)?;
                return Ok((served(Some(size), metadata::clean(bytes, media, Orientation::NoTransforms)?), None));
            }
            _ => Photo::open(bytes, media)?,
        };
        self.fits(photo.size)?;
        let clean = metadata::clean(bytes, media, photo.turned)?;
        // What is served has to read as what was sent did: one that only read by what was taken out is left out.
        Photo::open(&clean, media)?;
        let mut served = served(Some(photo.size), clean);
        let full = photo.size.0;
        let mut narrower: BTreeSet<u32> =
            self.shrink.widths.iter().map(|width| width.get()).filter(|&width| width < full).collect();
        // A browser picks from the copies alone, and a sharp screen is to have no less than what was sent.
        if !narrower.is_empty() && self.shrink.widths.iter().any(|width| width.get() >= full) {
            narrower.insert(full);
        }
        let Some(&widest) = narrower.last().filter(|_| !photo.moves()) else { return Ok((served, None)) };
        let reading = photo.reading(widest);
        // Before the cache is asked, so that what is served does not hang on what was built before.
        if reading.cost > self.shrink.memory {
            return Err(Photo::heavy(self.shrink.memory));
        }
        let mut wanted = Vec::new();
        for width in narrower {
            let Shrink { quality, speed, .. } = *self.shrink;
            let recipe = Avif { source: sent.hash, read: reading.size.0, width, quality, speed };
            match kept.find(&recipe) {
                Some(bytes) => served.copies.push((width, bytes)),
                None => wanted.push(recipe),
            }
        }
        let mut mean = Some(store::Mean { source: sent.hash, read: reading.size.0 });
        if let Some(found) = mean.and_then(|recipe| kept.find(&recipe)) {
            served.tint = Mean::tint(&found);
            mean = None;
        }
        if wanted.is_empty() && mean.is_none() {
            return Ok((served, None));
        }
        if let Some(verdict) = self.verdict(sent.hash, kept) {
            return Err(verdict);
        }
        // Some of them alone would have a browser take one that is too small.
        if self.shrink.later && !wanted.is_empty() {
            served.copies.clear();
        }
        Ok((served, Some(Work { source: sent.hash, photo, reading, mean, wanted })))
    }

    /// These in order, in batches that decode in the memory the host gives, each by what reading it takes. A batch is
    /// done before the next one starts, so no thread waits for memory another one holds.
    pub(super) fn batches<T>(&self, all: Vec<T>, cost: impl Fn(&T) -> u64) -> Vec<Vec<T>> {
        let (mut batches, mut left) = (vec![Vec::new()], self.shrink.together);
        for one in all {
            let cost = cost(&one);
            if cost > left {
                batches.push(Vec::new());
                left = self.shrink.together;
            }
            left = left.saturating_sub(cost);
            if let Some(batch) = batches.last_mut() {
                batch.push(one);
            }
        }
        batches
    }

    /// Makes what is still missing; the picture is decoded once.
    pub(super) fn finish<S: Store>(
        &self,
        (mut served, work): (Served, Option<Work<'_>>),
        kept: &Shelf<S>,
    ) -> Result<Served, Problem> {
        if let Some(Work { source, photo, reading, mean, wanted }) = work {
            let full =
                photo.decode(&reading, self.shrink.memory).map_err(|problem| self.refuse(source, problem, kept))?;
            if let Some(recipe) = mean {
                served.tint = Mean::tint(&kept.keep(&recipe, Mean::of(&full)));
            }
            for recipe in wanted {
                let bytes = Copy::of(photo.size, recipe.width)
                    .encode(&full, &recipe)
                    .map_err(|error| self.refuse(source, Photo::broken(&*error), kept))?;
                let bytes = kept.keep(&recipe, bytes);
                served.copies.push((recipe.width, bytes));
            }
            served.copies.sort_by_key(|(width, _)| *width);
        }
        Ok(served)
    }

    /// The size of an AVIF, which ink measures and never decodes.
    fn measured(&self, avif: &[u8]) -> Result<(u32, u32), Problem> {
        let size = imagesize::blob_size(avif).map_err(|error| Photo::broken(&error))?;
        let fit = |pixels: usize| u32::try_from(pixels).unwrap_or(u32::MAX);
        let size = (fit(size.width), fit(size.height));
        self.fits(size).map(|()| size)
    }

    /// Refuses a picture with more pixels than the host serves.
    fn fits(&self, (width, height): (u32, u32)) -> Result<(), Problem> {
        let fits = u64::from(width) * u64::from(height) <= self.shrink.pixels;
        if fits { Ok(()) } else { Err(Problem::PictureBig { width, height, limit: self.shrink.pixels }) }
    }

    /// Where the copy of `width` goes: beside the picture under its whole name, so `a.png` and `a.jpg` never
    /// share one, unless the writer sent a file of that name.
    pub(super) fn route(&self, source: &Path, width: u32, media: Media) -> Option<Route> {
        let extension = if media == Media::Jpeg { "jpg" } else { "avif" };
        let name = format!("{}-{width}w.{extension}", source.name());
        let path = source.sibling(&name)?;
        (!self.sent.contains(&path)).then(|| Route::kept(&path))
    }
}
