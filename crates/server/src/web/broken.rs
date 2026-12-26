use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use model::Handle;
use tokio::sync::Notify;

use super::Web;
use super::home::Whose;

/// The sites that a reader found broken, until whoever builds hears of them.
#[derive(Debug, Default)]
pub(super) struct Broken {
    writers: Mutex<BTreeSet<Handle>>,
    writer: Notify,
    home: Notify,
    /// Those whose site may show what the writer was told is gone, until a build says that it does not.
    doubted: Mutex<BTreeSet<Handle>>,
}

impl Broken {
    pub(super) fn found(&self, whose: &Whose) {
        match whose {
            Whose::Ink => self.home.notify_one(),
            Whose::Writer(handle) => {
                self.doubted.lock().unwrap_or_else(PoisonError::into_inner).insert(handle.clone());
                self.writers.lock().unwrap_or_else(PoisonError::into_inner).insert(handle.clone());
                self.writer.notify_one();
            }
        }
    }
}

impl Web {
    /// Waits until sites of writers were found broken, and says whose.
    pub async fn broken(&self) -> BTreeSet<Handle> {
        loop {
            let found = std::mem::take(&mut *self.broken.writers.lock().unwrap_or_else(PoisonError::into_inner));
            if !found.is_empty() {
                return found;
            }
            self.broken.writer.notified().await;
        }
    }

    /// Shows nothing of the sites of these before they were built.
    pub fn doubt(&self, handles: impl IntoIterator<Item = Handle>) {
        self.broken.doubted.lock().unwrap_or_else(PoisonError::into_inner).extend(handles);
    }

    /// Whether the site there is not to be shown as it is.
    #[must_use]
    pub fn doubts(&self, handle: &Handle) -> bool {
        self.broken.doubted.lock().unwrap_or_else(PoisonError::into_inner).contains(handle)
    }

    /// A site is what its writer was told it is.
    pub fn believe(&self, handle: &Handle) {
        self.broken.doubted.lock().unwrap_or_else(PoisonError::into_inner).remove(handle);
    }

    /// Waits until ink's own site was found broken.
    pub async fn broken_home(&self) {
        self.broken.home.notified().await;
    }
}
