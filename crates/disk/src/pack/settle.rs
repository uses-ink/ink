use std::fs::File;
use std::io::{BufWriter, Seek as _, Write as _};

use exn::ResultExt;
use model::{Codec, Hash, Record, Route};
use rayon::prelude::*;

use super::{List, Pack, Span};
use crate::error::Error;

/// What a site can be live without, and what is said of it.
impl Pack {
    /// How much more than twice the site it may hold before it is written anew: small sites are not worth the work.
    pub(super) const SLACK: u64 = 1 << 20;

    /// The same, which says of the sites it takes what made them, beside their folder: a site made by something else is to
    /// be built again.
    #[must_use]
    pub fn by(self, by: Option<Hash>) -> Self {
        Self { by, ..self }
    }

    /// Compresses what is new in the site there, keeps `record` with it, and waits until all of it is safe on the disk.
    ///
    /// # Errors
    /// When something cannot be written; what is live stays so.
    pub fn settle(&mut self, record: Option<&Record>) -> exn::Result<(), Error> {
        self.stands()?;
        let path = self.path();
        let failed = || Error::Write { path: path.clone() };
        // The files may be the same though something else made them now, and then this alone is to be written.
        let mut next = List { by: self.by, ..self.list.clone() };
        let mut out = Self::end(&self.file).or_raise(failed)?;
        self.squeezed(&mut next, &mut out)?;
        let known = self.list.record.map(|span| self.read(span)).transpose()?;
        let text = record.map(serde_json::to_vec).transpose().or_raise(failed)?;
        if let Some(text) = text.filter(|text| known.as_ref() != Some(text)) {
            next.record = Some(Self::add(&mut out, &text).or_raise(failed)?);
        }
        if next == self.list && next.safe && self.named {
            return Ok(());
        }
        next.safe = true;
        out.flush().or_raise(failed)?;
        if out.stream_position().or_raise(failed)? > next.live().saturating_mul(2).saturating_add(Self::SLACK) {
            drop(out);
            self.anew(next)
        } else {
            let head = next.put(&mut out)?;
            out.flush().or_raise(failed)?;
            drop(out);
            self.head(head, true)?;
            self.list = next;
            Ok(())
        }
    }

    /// Puts the site `next` lists in a pack of its own, without all that is no longer in it.
    fn anew(&mut self, mut next: List) -> exn::Result<(), Error> {
        let file = Self::beside(&self.folder)?;
        let failed = || Error::Write { path: self.folder.join(Self::NEXT) };
        let mut out = Self::end(&file).or_raise(failed)?;
        for span in next.spans_mut() {
            *span = Self::add(&mut out, &self.read(*span)?).or_raise(failed)?;
        }
        let head = next.put(&mut out)?;
        out.flush().or_raise(failed)?;
        drop(out);
        let before = (std::mem::replace(&mut self.file, file), std::mem::replace(&mut self.placed, false));
        let done = self.head(head, true);
        if self.placed {
            self.list = next;
        } else {
            // The list is of the file before, which is there still.
            (self.file, self.placed) = before;
        }
        done
    }

    /// Makes the compressed copies that files of `next` lack, and adds them to the pack.
    fn squeezed(&self, next: &mut List, out: &mut BufWriter<&File>) -> exn::Result<(), Error> {
        let failed = || Error::Write { path: self.path() };
        let items = next.files.iter();
        let lacking = items.flat_map(|(route, item)| {
            let codecs = Codec::of(item.media).iter().filter(|codec| !item.copies.contains_key(codec));
            codecs.map(|codec| (route.clone(), item.whole, *codec))
        });
        let lacking: Vec<(Route, Span, Codec)> = lacking.collect();
        // Written a few at a time, or all copies of a large site would be in memory at once.
        for some in lacking.chunks(rayon::current_num_threads().saturating_mul(4).max(1)) {
            let copies = some.par_iter().map_init(
                || self.squeeze.ready(),
                |squeezer, (_, whole, codec)| squeezer.copy(*codec, &self.read(*whole)?).or_raise(failed),
            );
            for ((route, _, codec), copy) in some.iter().zip(copies.collect::<exn::Result<Vec<_>, Error>>()?) {
                let span = Self::add(out, &copy).or_raise(failed)?;
                if let Some(item) = next.files.get_mut(route) {
                    item.copies.insert(*codec, span);
                }
            }
        }
        Ok(())
    }
}
