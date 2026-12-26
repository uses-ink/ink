//! Sites that are not shown until they are built, and whose build failed.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use model::Handle;
use tokio::sync::Notify;
use tokio::time::Instant;

use super::Press;
use crate::took::ms;

/// Whose they are, when each is tried again, and how long it was waited for that.
#[derive(Debug, Default)]
pub(super) struct Dark {
    sites: Mutex<BTreeMap<Handle, (Instant, Duration)>>,
    more: Notify,
}

impl Dark {
    /// The wait doubles up to this: what fails for good is said once a day.
    const LONGEST: Duration = Duration::from_hours(24);

    fn sites(&self) -> MutexGuard<'_, BTreeMap<Handle, (Instant, Duration)>> {
        self.sites.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has it tried again, first after `soon`, and later each time.
    fn wait(&self, handle: &Handle, soon: Duration) -> Duration {
        let mut sites = self.sites();
        let wait = sites.get(handle).map_or(soon, |(_, wait)| (*wait * 2).min(Self::LONGEST));
        sites.insert(handle.clone(), (Instant::now() + wait, wait));
        self.more.notify_one();
        wait
    }

    /// It is shown, or nobody's any more: a later failure is a new one, and waits as briefly as the first.
    pub(super) fn lit(&self, handle: &Handle) {
        self.sites().remove(handle);
    }

    /// Waits until the next is to be tried.
    async fn next(&self) -> Handle {
        loop {
            let more = self.more.notified();
            let next = self.sites().iter().map(|(handle, (when, _))| (*when, handle.clone())).min();
            let Some((when, handle)) = next else {
                more.await;
                continue;
            };
            tokio::select! { () = more => {} () = tokio::time::sleep_until(when) => return handle }
        }
    }
}

impl Press {
    /// Tries each again when it is time, one after the other, which leaves turns for those who send something.
    pub(super) async fn lighting(self: Arc<Self>) {
        loop {
            let handle = self.dark.next().await;
            self.relight(&handle).await;
        }
    }

    /// Builds a site, and again later when that fails and it is not shown: readers would find nothing until its writer sends
    /// something.
    pub(super) async fn relight(self: &Arc<Self>, handle: &Handle) {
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
        dark.lit(&robin);
        assert_eq!((dark.next().await, start.elapsed()), (wren.clone(), soon * 2));
        let waits = std::iter::repeat_with(|| dark.wait(&wren, soon)).take(30);
        assert_eq!(waits.last(), Some(Dark::LONGEST));
        assert_eq!(dark.sites().len(), 1);
        dark.lit(&wren);
        assert_eq!(dark.wait(&wren, soon), soon);
    }
}
