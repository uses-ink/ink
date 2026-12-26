//! The first look after a start. What was kept may be old: a backup, or a name that went elsewhere meanwhile. So a
//! domain is answered for only once its writer's has been looked at, and each waits for its own look alone.

use std::collections::BTreeSet;
use std::sync::{MutexGuard, PoisonError};

use model::{Front, Handle};

use super::Proof;
use crate::error::Error;
use crate::front::State;

impl Proof {
    /// Holds back every domain that is served until [first](Self::first) has looked at it. Whose they are, and with
    /// them whoever's books cannot be read.
    pub(crate) fn doubt(&self) -> exn::Result<Vec<Handle>, Error> {
        let served = |handle: &Handle| self.fronts.served(handle).map_or(true, |name| name.is_some());
        let served: Vec<_> = self.fronts.writers()?.there.into_iter().filter(served).collect();
        self.doubted().extend(served.iter().cloned());
        Ok(served)
    }

    /// Looks at the name a writer's site is served at, and answers for it from then on, whatever the look told: with a
    /// DNS that says nothing, what was served still is.
    pub(crate) async fn first(&self, handle: &Handle) -> exn::Result<Vec<Handle>, Error> {
        let looked = async {
            match self.fronts.book(handle)?.tie.filter(|tie| tie.state == State::Live) {
                Some(tie) => self.tried(handle, &tie).await,
                None => Ok(Vec::new()),
            }
        };
        let looked = looked.await;
        self.doubted().remove(handle);
        looked
    }

    /// Whose a name is, when it is still to be looked at.
    pub(crate) fn unseen(&self, name: &Front) -> exn::Result<Option<Handle>, Error> {
        let Some(handle) = self.fronts.holder(name)?.filter(|handle| self.doubted().contains(handle)) else {
            return Ok(None);
        };
        // One the host refuses is answered like any other nobody has, from the start.
        if !self.takes(name) || self.fronts.blocked(name)? {
            return Ok(None);
        }
        Ok((!self.fronts.gone(&handle)?).then_some(handle))
    }

    fn doubted(&self) -> MutexGuard<'_, BTreeSet<Handle>> {
        self.doubted.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
