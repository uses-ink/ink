mod count;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use model::{Handle, Route, Why};

pub use count::Count;

use crate::error::Error;
use crate::kept::Kept;
use crate::layout::Layout;
use crate::writers::{Gone, Writers};

/// How often the pages of each site are read, and from where. Nothing of who reads is kept: a page is counted, never a
/// person.
#[derive(Debug)]
pub struct Reads {
    layout: Layout,
    clock: fn() -> Timestamp,
    /// What was read since it was last written down.
    new: Mutex<BTreeMap<Handle, Count>>,
    /// Held while that is written, so that nothing is counted twice or lost.
    write: Mutex<()>,
}

impl Reads {
    pub fn new(layout: Layout, clock: fn() -> Timestamp) -> Self {
        Self { layout, clock, new: Mutex::default(), write: Mutex::default() }
    }

    /// The day it is, in UTC.
    pub fn today(&self) -> Date {
        (self.clock)().to_zoned_datetime(TimeZone::UTC).date()
    }

    /// A page was read, by someone who followed a link at `from` if that is known.
    pub fn note(&self, handle: &Handle, page: &Route, from: Option<String>) {
        let today = self.today();
        let mut new = self.new.lock().unwrap_or_else(PoisonError::into_inner);
        new.entry(handle.clone()).or_default().note(today, page, from);
    }

    /// All that is known of a writer's site.
    ///
    /// # Errors
    /// When it cannot be read or written.
    pub fn of(&self, handle: &Handle) -> exn::Result<Count, Error> {
        let _one = self.write.lock().unwrap_or_else(PoisonError::into_inner);
        let new = self.new.lock().unwrap_or_else(PoisonError::into_inner).remove(handle);
        let Some(new) = new else { return Ok(self.kept(handle).read()?.unwrap_or_default()) };
        self.add(handle, &new).inspect_err(|_| self.again(handle, &new))
    }

    /// Writes down what was read since the last time.
    pub fn settle(&self) {
        let _one = self.write.lock().unwrap_or_else(PoisonError::into_inner);
        let new = std::mem::take(&mut *self.new.lock().unwrap_or_else(PoisonError::into_inner));
        for (handle, new) in new {
            if let Err(error) = self.add(&handle, &new) {
                tracing::error!(%handle, error = %Why::of(&error), "how often a site is read is not written down yet");
                self.again(&handle, &new);
            }
        }
    }

    fn add(&self, handle: &Handle, new: &Count) -> exn::Result<Count, Error> {
        let kept = self.kept(handle);
        let mut count = kept.read()?.unwrap_or_default();
        count.add(new, self.today());
        // One who left meanwhile has nothing here any more, and gets nothing new.
        let writers = Writers::new(self.layout.clone());
        if !writers.closed(handle)? {
            kept.replace(&count)?;
            // They are marked before their things are deleted, so whoever left since is seen here.
            if writers.gone(handle)? == Some(Gone::Left) {
                kept.delete()?;
            }
        }
        Ok(count)
    }

    /// Puts back what could not be written.
    fn again(&self, handle: &Handle, new: &Count) {
        let today = self.today();
        self.new.lock().unwrap_or_else(PoisonError::into_inner).entry(handle.clone()).or_default().add(new, today);
    }

    fn kept(&self, handle: &Handle) -> Kept<Count> {
        Kept::at(self.layout.reads(handle))
    }
}
