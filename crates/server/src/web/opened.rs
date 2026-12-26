use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError, RwLock, TryLockError};

use camino::Utf8Path;
use disk::{Boot, Error, Published, Sight};
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use model::{Handle, Route};

use super::Web;
use super::home::Whose;

/// The sites that were asked for.
pub(super) type Opened = BTreeMap<Whose, Arc<Open>>;

/// A site that was asked for, as it was found.
#[derive(Debug)]
pub(super) struct Open {
    last: RwLock<Option<Arc<Sight>>>,
    /// Held by whoever reads what is there now.
    turn: Mutex<()>,
    /// How often that is read: a list may be long, and a build that was taken over can change it all the time.
    lists: DefaultDirectRateLimiter,
}

impl Open {
    fn last(&self) -> Option<Arc<Sight>> {
        self.last.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn found(&self, sight: Option<Arc<Sight>>) {
        *self.last.write().unwrap_or_else(PoisonError::into_inner) = sight;
    }

    /// The site as it is now. While someone reads that, and when it changed more often than builds may change it, the one
    /// before. One that is not all there is told of by `broken`.
    fn site(
        &self,
        folder: &Utf8Path,
        boot: Option<&Boot>,
        broken: impl FnOnce(),
    ) -> exn::Result<Option<Arc<Published>>, Error> {
        let known = self.last();
        if let Some(sight) = known.as_ref().filter(|sight| sight.current()) {
            return sight.site();
        }
        let _turn = match (self.turn.try_lock(), known) {
            (Ok(turn), _) => turn,
            (Err(TryLockError::WouldBlock), Some(sight)) => return sight.site(),
            (Err(_), _) => self.turn.lock().unwrap_or_else(PoisonError::into_inner),
        };
        // Whoever had the turn before may have read it.
        let known = self.last();
        if let Some(sight) = known.as_ref().filter(|sight| sight.current()) {
            return sight.site();
        }
        if !Sight::any(folder) {
            self.found(None);
            return Ok(None);
        }
        if self.lists.check().is_err() {
            return known.map_or_else(|| exn::bail!(Error::Garbled { path: folder.to_owned() }), |sight| sight.site());
        }
        let sight = Sight::of(folder, boot)?.map(Arc::new);
        if sight.as_ref().is_some_and(|sight| !sight.sound()) {
            broken();
        }
        self.found(sight.clone());
        sight.map_or(Ok(None), |sight| sight.site())
    }
}

impl Web {
    /// How often a build writes the list of its site: once it is live, and once that is safe on the disk.
    const LISTS: std::num::NonZeroU32 = std::num::NonZeroU32::MIN.saturating_add(1);

    /// Lets go of a site that was taken down, and of the disk it held.
    pub fn forget(&self, handle: &Handle) {
        self.open.write().unwrap_or_else(PoisonError::into_inner).remove(&Whose::Writer(handle.clone()));
    }

    /// Whether a writer's site has something there; not when it cannot be read.
    pub(crate) fn has(&self, handle: &Handle, route: &Route) -> bool {
        self.site(&Whose::Writer(handle.clone())).is_ok_and(|site| site.is_some_and(|site| site.get(route).is_some()))
    }

    /// The site as it is now: one opened before is looked at again each time.
    pub(super) fn site(&self, whose: &Whose) -> exn::Result<Option<Arc<Published>>, Error> {
        let folder = match whose {
            Whose::Ink => self.layout.home(),
            Whose::Writer(handle) => self.layout.site(handle),
        };
        let open = self.open.read().unwrap_or_else(PoisonError::into_inner);
        let known = open.get(whose).map(Arc::clone);
        drop(open);
        let open = match known {
            Some(open) => open,
            // Anyone may ask for any name.
            None if !Sight::any(&folder) => return Ok(None),
            None => {
                let mut open = self.open.write().unwrap_or_else(PoisonError::into_inner);
                Arc::clone(open.entry(whose.clone()).or_insert_with(|| {
                    let lists = RateLimiter::direct(Quota::per_minute(self.builds.saturating_mul(Self::LISTS)));
                    Arc::new(Open { last: RwLock::default(), turn: Mutex::default(), lists })
                }))
            }
        };
        open.site(&folder, self.boot.as_ref(), || self.broken.found(whose))
    }
}
