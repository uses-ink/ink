//! No more room where sites are written. A program that was taken over may have filled it, and who that was cannot be told: what
//! builds left is deleted, all of which is made again, but for the sites.

use std::sync::TryLockError;

use disk::Pack;
use model::{Handle, Why};

use super::{Desk, Press};
use crate::error::Error;
use crate::kept::{self, All};

/// Where a build that had no room looks for some.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    /// In what is of the same writer: whoever filled it runs into the end too.
    Own,
    /// In what is of all who are not at work.
    Idle,
    /// Nowhere any more.
    None,
}

impl Press {
    /// Makes room for a build of this writer, whose turn it is, and says where the next that has none is to look. `None` when
    /// there is no more to be had.
    pub(super) async fn clear_room(&self, look: Look, handle: &Handle) -> Option<Look> {
        match look {
            Look::Own => {
                self.trim(handle);
                Some(Look::Idle)
            }
            // A builder that was taken over may say it to have everyone's deleted.
            Look::Idle if !self.tight() => {
                tracing::warn!(%handle, "a build or a push says that there is no more room, and there is");
                Some(Look::None)
            }
            Look::Idle => {
                tracing::warn!(%handle, "there is no more room for builds, and all that they left beside sites is deleted");
                self.trim(handle);
                let all = tokio::task::block_in_place(|| kept::folders::<Handle>(&self.layout.builds()));
                let all = all.unwrap_or_else(|error| All { there: Vec::new(), bad: vec![error] });
                // What is no writer's is fine here: a volume may have a folder of its file system's own.
                for error in all.bad.iter().filter(|error| !matches!(***error, Error::Stray { .. })) {
                    tracing::error!(error = %Why::of(error), "who else has builds is not known");
                }
                for other in all.there.into_iter().filter(|other| other != handle) {
                    self.trim_idle(&other).await;
                }
                Some(Look::None)
            }
            Look::None => {
                tracing::error!(%handle, "there is no room for builds: it takes a larger disk, or fewer sites");
                None
            }
        }
    }

    /// Makes room for the next push of a writer whose last had none.
    pub async fn make_room(&self, desk: &Desk) {
        let _turn = desk.turn.lock().await;
        self.clear_room(Look::Idle, &desk.handle).await;
    }

    /// Whether less is free for builds than one of them may take.
    fn tight(&self) -> bool {
        let builds = self.layout.builds();
        match rustix::fs::statvfs(builds.as_std_path()) {
            Ok(disk) => {
                let each = Pack::most(self.worker.output).saturating_add(self.worker.cache);
                disk.f_bavail.saturating_mul(disk.f_frsize) < each
            }
            Err(error) => {
                tracing::error!(%error, path = %builds, "how much room builds have is not known");
                false
            }
        }
    }

    /// Waits until every build that is at work now has ended, for one of those may hold the room. Whether the folder still has
    /// to be built then.
    pub(super) async fn room_again(&self, desk: &Desk) -> bool {
        let wait = tokio::time::sleep(self.worker.time);
        self.stop.run_until_cancelled(wait).await.is_some()
            && tokio::task::block_in_place(|| self.layout.due(&desk.handle).exists())
    }

    /// Deletes what the builds and pushes of a writer left, unless one is at work.
    async fn trim_idle(&self, handle: &Handle) {
        let setup = self.setup(handle);
        // Nobody is waited for: they may wait for whoever asks.
        let Ok(_turn) = setup.turn.try_lock() else { return };
        let desk = match setup.desk.try_lock() {
            Ok(desk) => desk.clone(),
            Err(TryLockError::Poisoned(desk)) => desk.into_inner().clone(),
            Err(TryLockError::WouldBlock) => return,
        };
        let photos = desk.as_ref().map(|desk| desk.photos.try_turn());
        let push = desk.as_ref().map(|desk| desk.repo.try_enter());
        // One that is ready for the next build may hold files that have no name any more.
        self.bench.dismiss(handle).await;
        if !matches!(photos, Some(None)) {
            self.trim(handle);
        }
        if !matches!(push, Some(None)) {
            Self::said(handle, tokio::task::block_in_place(|| self.layout.refuse(handle)));
        }
    }

    fn trim(&self, handle: &Handle) {
        Self::said(handle, tokio::task::block_in_place(|| self.layout.trim(handle)));
    }

    fn said(handle: &Handle, done: exn::Result<(), Error>) {
        if let Err(error) = done {
            tracing::error!(%handle, error = %Why::of(&error), "what builds left could not be deleted");
        }
    }
}
