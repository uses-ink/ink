mod aged;
mod count;
mod dates;
mod fetcher;
mod few;
mod over;
mod page;
mod run;
mod series;
mod source;
mod span;
#[cfg(test)]
mod tests;
mod unread;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};

use jiff::Timestamp;
use jiff::civil::{Date, DateTime};
use model::{Handle, Route, Why};

pub use aged::Uptime;
#[cfg(test)]
pub use aged::{Aged, Leap};
pub use count::{Count, Hit};
pub use fetcher::Fetcher;
use few::Weigh as _;
pub use over::{Astray, Bars, Often, Over, Pace};
pub use page::Page;
pub use run::{Day, Step};
pub use series::Series;
pub use source::{Host, Named, Source};
pub use span::{Span, SpanError};

use crate::error::Error;
use crate::kept::Kept;
use crate::layout::Layout;
use crate::writers::{Gone, Writers};
use dates::Dates;

/// How often the pages of each site are read, and from where. Nothing of who reads is kept: a page is counted, never a
/// person.
#[derive(Debug)]
pub struct Reads {
    layout: Layout,
    dates: Dates,
    /// What was read since it was last written down.
    new: Mutex<BTreeMap<Handle, Count>>,
    /// Held while that is written, so that nothing is counted twice or lost.
    write: Mutex<()>,
}

impl Reads {
    pub fn new(layout: Layout, clock: fn() -> Timestamp) -> Self {
        Self::on(layout, clock, Uptime::now)
    }

    /// The same on a system that says how long it is `up`.
    fn on(layout: Layout, clock: fn() -> Timestamp, up: fn() -> Uptime) -> Self {
        let dates = Dates::new(&layout, clock, up, || {
            let all = Self::everyone(&layout).into_iter();
            // One that cannot be read is told of when it is needed.
            all.filter_map(|handle| Kept::<Count>::at(layout.reads(&handle)).read().ok()??.site.last(Day(Date::MAX)))
                .max()
        });
        Self { layout, dates, new: Mutex::default(), write: Mutex::default() }
    }

    /// The moment it is, in UTC, but never on a day before the last they aged on.
    pub fn now(&self) -> DateTime {
        self.dates.now()
    }

    /// Something of a writer's was asked for.
    pub fn note(&self, handle: &Handle, hit: Hit<'_>) {
        let now = self.now();
        let mut new = self.new.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(count) = new.get_mut(handle) {
            count.note(now, hit);
        } else {
            new.entry(handle.clone()).or_default().note(now, hit);
        }
    }

    /// All that is known of a writer's site up to now, written down or not.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn of(&self, handle: &Handle) -> exn::Result<Count, Error> {
        let _one = self.write.lock().unwrap_or_else(PoisonError::into_inner);
        let mut count = self.known(handle)?;
        let new = self.new.lock().unwrap_or_else(PoisonError::into_inner).get(handle).cloned();
        if let Some(new) = new {
            count.take(new, self.dates.weighs());
        }
        Ok(count)
    }

    /// Writes down what was read since the last time, one site after the other. Once a day it goes through all of them, for
    /// what is over has to go from a site nobody reads too. `has` says which addresses of a site lead somewhere.
    pub fn settle(&self, has: impl Fn(&Handle, &Route) -> bool) {
        let over = self.dates.over();
        let mut due: BTreeSet<_> = self.new.lock().unwrap_or_else(PoisonError::into_inner).keys().cloned().collect();
        if over.is_some() {
            due.extend(Self::everyone(&self.layout));
        }
        let now = self.dates.weighs();
        for handle in due {
            // One at a time, so that nobody who asks for theirs waits for all.
            let _one = self.write.lock().unwrap_or_else(PoisonError::into_inner);
            let new = self.new.lock().unwrap_or_else(PoisonError::into_inner).remove(&handle);
            if let Err(error) = self.write(&handle, new.as_ref(), (now, over), |route| has(&handle, route)) {
                tracing::error!(%handle, error = %Why::of(&error), "how often a site is read is not written down yet");
                self.again(&handle, new, now);
            }
        }
        if let Some(over) = over {
            self.dates.gone(over);
        }
    }

    fn everyone(layout: &Layout) -> Vec<Handle> {
        layout.everyone().map_or_else(
            |error| {
                tracing::error!(error = %Why::of(&error), "which sites were read is not known");
                Vec::new()
            },
            |all| {
                for error in &all.bad {
                    tracing::error!(error = %Why::of(error), "what was read of someone does not age");
                }
                all.there
            },
        )
    }

    /// Fails only when nothing was written.
    fn write(
        &self,
        handle: &Handle,
        new: Option<&Count>,
        (now, over): (DateTime, Option<DateTime>),
        has: impl Fn(&Route) -> bool,
    ) -> exn::Result<(), Error> {
        let writers = Writers::new(self.layout.clone());
        let new = match writers.gone(handle)? {
            // They have nothing here any more, and get nothing new.
            Some(Gone::Left) => return Ok(()),
            // What is kept of them ages as everybody's does.
            Some(Gone::Closed) => None,
            None => new,
        };
        let mut count = self.known(handle)?;
        let was = new.is_none().then(|| count.clone());
        count.take(new.cloned().unwrap_or_default(), now);
        if let Some(over) = over {
            count.age(over);
        }
        count.found(has);
        if let Some(over) = over {
            self.expire(handle, &mut count, Day::of(over));
        }
        if was.as_ref() == Some(&count) {
            return Ok(());
        }
        let kept = Kept::<Count>::at(self.layout.reads(handle));
        kept.put(&count)?;
        if let Err(error) = kept.settle() {
            tracing::error!(%handle, error = %Why::of(&error), "how often a site is read may not outlast a power cut");
        }
        // They are marked before their things are deleted, so whoever left since is seen here.
        let left =
            writers.gone(handle).and_then(|gone| if gone == Some(Gone::Left) { kept.delete() } else { Ok(false) });
        if let Err(error) = left {
            tracing::error!(%handle, error = %Why::of(&error), "what was read of someone who left may still be here");
        }
        Ok(())
    }

    /// Puts back what could not be written, before what came since.
    fn again(&self, handle: &Handle, old: Option<Count>, now: DateTime) {
        let Some(mut all) = old else { return };
        let mut new = self.new.lock().unwrap_or_else(PoisonError::into_inner);
        let later = new.entry(handle.clone()).or_default();
        all.add(later, now);
        *later = all;
    }
}
