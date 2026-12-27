use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use model::{Handle, Why};

use tracing::Instrument as _;

use super::bench::Rank;
use super::{Press, short};
use crate::error::Error;
use crate::kept::{self, Kept};

/// A writer and when a post of theirs that waits is due.
type Next = (Timestamp, Handle);

impl Press {
    /// Builds each site again when the day of a post that waits has come, until `stop`. What was due while no server
    /// ran is built first. One that could not be built is tried again by the next build of it, or the next server.
    pub async fn wait(self: Arc<Self>, stop: impl Future<Output = ()>) {
        let clearing = Arc::clone(&self).clearing();
        let mend = Arc::clone(&self).mend();
        let light = Arc::clone(&self).lighting();
        tokio::select! {
            () = self.ripen(stop) => {} () = short::telling() => {} () = clearing => {} () = mend => {} () = light => {}
        }
        // What the last minute refused.
        short::told();
    }

    /// Deletes once a day what was deleted and could not all be taken off the disk then.
    async fn clearing(self: Arc<Self>) {
        let day = Duration::from_hours(24);
        // A start sweeps before this.
        let mut days = tokio::time::interval_at(tokio::time::Instant::now() + day, day);
        loop {
            days.tick().await;
            if let Err(error) = tokio::task::block_in_place(|| self.layout.clear()) {
                tracing::error!(error = %Why::of(&error), "what was deleted is on the disk still");
            }
        }
    }

    async fn ripen(self: Arc<Self>, stop: impl Future<Output = ()>) {
        let mut tried = BTreeMap::new();
        let mut stop = std::pin::pin!(stop);
        loop {
            // Asked for before the files are read, so that no change in between is missed.
            let changed = self.ahead.notified();
            let next = tokio::task::block_in_place(|| self.next(&tried)).unwrap_or_else(|error| {
                tracing::error!(error = %Why::of(&error), "which posts wait is not known");
                None
            });
            // Even with nothing to wait for: the host may have made one due from outside this server.
            let nap = next.as_ref().map_or(Duration::MAX, |(when, _)| self.until(*when)).min(self.share.nap);
            tokio::select! {
                () = &mut stop => return,
                () = changed => {}
                () = tokio::time::sleep(nap) => if let Some(next) = next.filter(|(when, _)| self.until(*when).is_zero()) {
                    let (when, handle) = next;
                    // Once there is a turn, which is for the build to take: so whoever sends something now is not behind all that
                    // are due.
                    tokio::select! { () = &mut stop => return, turn = self.bench.turns.turn(Rank::Behind) => drop(turn) }
                    tried.insert(handle.clone(), when);
                    // The build has a life of its own: a server that stops waits for it as for any other.
                    let press = Arc::clone(&self);
                    self.spawn(async move { press.redo(&handle).await }.instrument(tracing::error_span!("ahead")));
                }
            }
        }
    }

    /// Keeps when the next post of a writer is due, as their last build said; `None` when none waits.
    pub(super) fn await_next(&self, handle: &Handle, next: Option<Timestamp>) -> exn::Result<(), Error> {
        let kept = Kept::at(self.layout.ahead(handle));
        // One that cannot be read is written anew.
        if kept.read().is_ok_and(|kept| kept == next) {
            return Ok(());
        }
        match next {
            Some(when) => kept.replace(&when)?,
            None => drop(kept.delete()?),
        }
        self.ahead.notify_one();
        Ok(())
    }

    /// Who is due next, but for those that were `tried`.
    fn next(&self, tried: &BTreeMap<Handle, Timestamp>) -> exn::Result<Option<Next>, Error> {
        let mut all = BTreeSet::new();
        for handle in kept::names::<Handle>(&self.layout.aheads())? {
            match Kept::<Timestamp>::at(self.layout.ahead(&handle)).read() {
                Ok(when) => all.extend(when.map(|when| (when, handle))),
                Err(error) => {
                    tracing::error!(%handle, error = %Why::of(&error), "when their next post is due is not known");
                }
            }
        }
        Ok(all.into_iter().find(|(when, handle)| tried.get(handle) != Some(when)))
    }

    /// How long it is until then; nothing when that is past.
    fn until(&self, when: Timestamp) -> Duration {
        when.duration_since((self.worker.clock)()).try_into().unwrap_or(Duration::ZERO)
    }
}
