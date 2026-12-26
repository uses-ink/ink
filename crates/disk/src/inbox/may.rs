use std::fmt;
use std::ops::Deref;
use std::sync::{Arc, MutexGuard};

use super::{Held, Inbox, Tree, Untold};
use crate::error::Error;

/// Whether whoever changes the folder through this [`Inbox`] still may, asked before every change.
#[derive(Clone, Default)]
pub(super) struct May(Option<Arc<dyn Fn() -> bool + Send + Sync>>);

/// That whoever changes the folder still may, asked just now. The folder stays locked until this is dropped: what is
/// kept beside it, like the branch of a push, is changed meanwhile.
#[must_use]
#[derive(Debug)]
pub struct Still<'a>(#[expect(dead_code, reason = "held as long as the change takes")] MutexGuard<'a, Held>);

impl fmt::Debug for May {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_some() { "May(asks)" } else { "May(always)" })
    }
}

impl Deref for Inbox {
    type Target = Tree;

    fn deref(&self) -> &Tree {
        &self.tree
    }
}

impl Inbox {
    /// The same folder, for one who may change it only as long as `may` says so. It is asked with the folder locked, so
    /// that nothing of theirs changes once it says no, however long ago it was sent.
    #[must_use]
    pub fn only(&self, may: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self { tree: Arc::clone(&self.tree), may: May(Some(Arc::new(may))), untold: Untold::default() }
    }

    /// Whether it takes changes from whoever has it.
    ///
    /// # Errors
    /// Why not.
    pub fn takes(&self) -> exn::Result<Still<'_>, Error> {
        let held = self.lock();
        self.open_still(Self::ROOT)?;
        Ok(Still(held))
    }

    /// Makes sure that it still takes changes, and from whoever asks: with the folder locked.
    pub(super) fn open_still(&self, path: &str) -> exn::Result<(), Error> {
        if self.shut.load(std::sync::atomic::Ordering::Relaxed) {
            exn::bail!(Error::Shut { path: path.into() });
        }
        if self.may.0.as_ref().is_some_and(|may| !may()) {
            exn::bail!(Error::Barred { path: path.into() });
        }
        Ok(())
    }
}
