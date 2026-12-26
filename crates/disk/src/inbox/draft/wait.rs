//! A draft that is whole and kept later, with others.

use std::sync::atomic::Ordering;

use super::Draft;

impl Draft {
    /// It is whole and will be kept with others: what it takes the place of is as good as gone for those written
    /// meanwhile, or a full folder would take none of them anew.
    pub fn wait(&mut self) {
        let _held = self.inbox.lock();
        self.leaving = self.over.as_ref().map_or(0, |over| over.bytes);
        self.inbox.leaving.fetch_add(self.leaving, Ordering::Relaxed);
    }

    /// It waits no longer. With `held` locked.
    pub(super) fn done_waiting(&mut self) {
        self.inbox.leaving.fetch_sub(std::mem::take(&mut self.leaving), Ordering::Relaxed);
    }
}
