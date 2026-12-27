//! Sites that are not shown until they are built, and whose build failed.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use model::Handle;
use tokio::sync::Notify;
use tokio::task::{JoinError, JoinSet};
use tokio::time::Instant;
use tracing::Instrument as _;

use super::Press;
use crate::took::ms;

/// Whose they are, when each is tried again, and how long it was waited for that.
#[derive(Debug, Default)]
pub(super) struct Dark {
    /// With no moment while it is tried.
    sites: Mutex<BTreeMap<Handle, (Option<Instant>, Duration)>>,
    more: Notify,
}

impl Dark {
    /// The wait doubles up to this: what fails for good is said once a day.
    const LONGEST: Duration = Duration::from_hours(24);

    fn sites(&self) -> MutexGuard<'_, BTreeMap<Handle, (Option<Instant>, Duration)>> {
        self.sites.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has it tried again, first after `soon`, and later each time.
    fn wait(&self, handle: &Handle, soon: Duration) -> Duration {
        let mut sites = self.sites();
        let wait = sites.get(handle).map_or(soon, |(_, wait)| (*wait * 2).min(Self::LONGEST));
        sites.insert(handle.clone(), (Some(Instant::now() + wait), wait));
        self.more.notify_one();
        wait
    }

    /// It is shown, or nobody's any more: a later failure is a new one, and waits as briefly as the first.
    pub(super) fn lit(&self, handle: &Handle) {
        self.sites().remove(handle);
    }

    /// Waits until the next is to be tried, which whoever asked does now: it is not told of again before that failed.
    async fn next(&self) -> Handle {
        loop {
            let more = self.more.notified();
            let next = self.sites().iter().filter_map(|(handle, (when, _))| Some(((*when)?, handle.clone()))).min();
            let Some((when, handle)) = next else {
                more.await;
                continue;
            };
            tokio::select! {
                () = more => {}
                () = tokio::time::sleep_until(when) => {
                    // It may have been built just now, or have failed once more.
                    if let Some(site) = self.sites().get_mut(&handle).filter(|site| site.0 == Some(when)) {
                        site.0 = None;
                        return handle;
                    }
                }
            }
        }
    }
}

/// A site being tried: however that ends, it is tried again unless it is shown.
struct Tried<'a> {
    dark: &'a Dark,
    handle: &'a Handle,
}

impl Drop for Tried<'_> {
    fn drop(&mut self) {
        let left = self.dark.sites().get(self.handle).is_some_and(|(when, _)| when.is_none());
        if left {
            self.dark.wait(self.handle, Press::SOON);
        }
    }
}

impl Press {
    /// Tries each again when it is time, only so many at once, which leaves a turn for those who send something.
    pub(super) async fn lighting(self: Arc<Self>) {
        let mut under = JoinSet::new();
        loop {
            self.beside(&mut under).await;
            let handle = self.dark.next().await;
            let press = Arc::clone(&self);
            under.spawn(async move { press.relight(&handle).await }.in_current_span());
        }
    }

    /// Waits until one more build that nobody waits for has a place beside these.
    pub(super) async fn beside(&self, under: &mut JoinSet<()>) {
        while let Some(done) = under.try_join_next() {
            Self::over(done);
        }
        while under.len() >= self.bench.turns.behind() {
            if let Some(done) = under.join_next().await {
                Self::over(done);
            }
        }
    }

    /// Says so when one of them did not come to its end.
    pub(super) fn over(done: Result<(), JoinError>) {
        if let Err(error) = done {
            tracing::error!(%error, "a site was not built, for that ended before its time");
        }
    }

    /// Builds a site, and again later when that fails and it is not shown: readers would find nothing until its writer sends
    /// something.
    pub(super) async fn relight(self: &Arc<Self>, handle: &Handle) {
        let _tried = Tried { dark: &self.dark, handle };
        self.redo(handle).await;
        let gone = tokio::task::block_in_place(|| self.writers.closed(handle)).unwrap_or(false);
        if gone || !self.web.doubts(handle) {
            self.dark.lit(handle);
            return;
        }
        let again_ms = ms(self.dark.wait(handle, Self::SOON));
        tracing::error!(%handle, again_ms, "a site is not shown, for it could not be built, which is tried again then or at a start");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn each_waits_longer_each_time_and_is_there_once() {
        let (dark, soon) = (Dark::default(), Duration::from_secs(1));
        let (wren, robin): (Handle, Handle) = ("wren".parse().unwrap(), "robin".parse().unwrap());
        let start = Instant::now();
        assert_eq!([dark.wait(&wren, soon), dark.wait(&wren, soon)], [soon, soon * 2]);
        dark.wait(&robin, soon);
        assert_eq!((dark.next().await, start.elapsed()), (robin.clone(), soon));
        // While that one is tried, however long it takes.
        assert_eq!((dark.next().await, start.elapsed()), (wren.clone(), soon * 2));
        dark.lit(&robin);
        let waits = std::iter::repeat_with(|| dark.wait(&wren, soon)).take(30);
        assert_eq!(waits.last(), Some(Dark::LONGEST));
        assert_eq!(dark.sites().len(), 1);
        dark.lit(&wren);
        assert_eq!(dark.wait(&wren, soon), soon);
        // One that breaks off is not forgotten, and one that is shown is.
        assert_eq!(dark.next().await, wren);
        drop(Tried { dark: &dark, handle: &wren });
        assert_eq!(dark.next().await, wren);
        dark.lit(&wren);
        drop(Tried { dark: &dark, handle: &wren });
        assert!(dark.sites().is_empty());
    }
}
