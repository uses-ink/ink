use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError};

use disk::{Error, Published, Sight};
use model::{Handle, Route};

use super::Web;
use super::home::Whose;

/// The sites that were asked for, as they were found.
pub(super) type Opened = BTreeMap<Whose, Arc<Sight>>;

impl Web {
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
        let open = self.open.read().unwrap_or_else(PoisonError::into_inner);
        let known = open.get(whose).map(Arc::clone);
        drop(open);
        if let Some(sight) = known.as_ref().filter(|sight| sight.current()) {
            return sight.site();
        }
        let folder = match whose {
            Whose::Ink => self.layout.home(),
            Whose::Writer(handle) => self.layout.site(handle),
        };
        let sight = Sight::of(&folder, self.boot.as_ref())?.map(Arc::new);
        if sight.as_ref().is_some_and(|sight| !sight.sound()) {
            self.broken.found(whose);
        }
        if sight.is_some() || known.is_some() {
            let mut open = self.open.write().unwrap_or_else(PoisonError::into_inner);
            match &sight {
                Some(sight) => drop(open.insert(whose.clone(), Arc::clone(sight))),
                None => drop(open.remove(whose)),
            }
        }
        sight.map_or(Ok(None), |sight| sight.site())
    }
}
