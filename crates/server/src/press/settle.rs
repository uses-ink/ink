use std::sync::Arc;

use disk::Held;
use model::{Order, Why};

use super::bench::Seat;
use super::full::Look;
use super::hand::Settled;
use super::{Desk, Press, Told};
use crate::error::Error;

impl Press {
    /// Waits until a site that is `live` is safe on the disk, and notes what a folder that `held` so much took. Until then the
    /// folder stays due, so a power cut has it built again. So does one that failed, for the site is not what the folder says,
    /// and one with pictures to shrink. A builder that dies before that is done has the folder built once more, as one
    /// that dies sooner does. Whether it is left undone for want of room, of which there is more then.
    pub(super) async fn settle(&self, desk: &Arc<Desk>, order: &Order, mut seat: Seat, live: bool, held: Held) -> bool {
        let handle = &desk.handle;
        let settled = seat.hand.settled().await;
        desk.need.late(settled.as_ref().is_err_and(|error| matches!(**error, Error::Slow { .. })));
        let ((safe, short), seat) = match settled {
            Ok(settled) => (Self::safe(desk, settled), Some(seat)),
            Err(error) => {
                let again = self.worth(desk, &seat, held, &error);
                seat.clear().await;
                let lost = "a site is live, and may not outlast a power cut";
                if again {
                    tracing::warn!(%handle, error = %Why::of(&error), "a build died once its site was live, and starts anew with more memory");
                    let anew = self.anew(desk, order).await;
                    // Or closed since, which has put their site back.
                    if self.closed(desk) {
                        if let Ok((_, seat)) = anew {
                            seat.clear().await;
                        }
                        self.shut(desk).await;
                        return false;
                    }
                    match anew {
                        Ok((settled, seat)) => (Self::safe(desk, settled), Some(seat)),
                        Err(error) => {
                            tracing::error!(%handle, error = %Why::of(&error), "{lost}");
                            ((false, false), None)
                        }
                    }
                } else {
                    tracing::error!(%handle, error = %Why::of(&error), "{lost}");
                    ((false, false), None)
                }
            }
        };
        if live && safe && desk.photos.done() {
            Self::built(desk);
        }
        let Some(seat) = seat else { return false };
        if let Some(usage) = seat.hand.usage() {
            tracing::debug!(%handle, peak = usage.peak, lease = seat.bytes(), "what a build took");
            desk.need.learn(usage.peak, held);
        }
        // One that had no room holds on to what is deleted next.
        if safe && !short && seat.hand.lasting && self.worker.remembers(&desk.inbox) {
            self.bench.keep(seat).await;
        } else {
            seat.clear().await;
        }
        if short {
            for look in [Look::Own, Look::Idle] {
                self.clear_room(look, handle).await;
            }
        }
        short
    }

    /// Whether the site is safe on the disk, and whether there was too little room, once what was left undone is in the log.
    fn safe(desk: &Desk, Settled { safe, short, trouble }: Settled) -> (bool, bool) {
        if let Some(trouble) = trouble {
            tracing::error!(handle = %desk.handle, safe, trouble, "a build left something undone");
        }
        (safe, short)
    }

    fn built(desk: &Desk) {
        if let Err(error) = tokio::task::block_in_place(|| desk.inbox.built()) {
            tracing::error!(handle = %desk.handle, error = %Why::of(&error), "a site will be built again");
        }
    }

    /// Whether the host closed a writer; so too when that cannot be told, for then nothing of theirs is built.
    pub(super) fn closed(&self, desk: &Desk) -> bool {
        !matches!(tokio::task::block_in_place(|| self.writers.closed(&desk.handle)), Ok(false))
    }

    /// Takes down the site of a writer who is [`closed`](Self::closed), and what they are told then. Whoever builds for them
    /// has ended by then, or would go on writing in what is deleted.
    pub(super) async fn shut(&self, desk: &Desk) -> Told {
        let handle = &desk.handle;
        let closed = tokio::task::block_in_place(|| self.writers.closed(handle));
        if matches!(closed, Ok(true)) {
            // Sessions they had open take nothing more either.
            desk.shut();
            self.bench.dismiss(handle).await;
        }
        let finished = closed.and_then(|_| tokio::task::block_in_place(|| self.writers.finish(handle)));
        self.web.forget(handle);
        match finished {
            Ok(()) => Told::no("this site is closed"),
            Err(error) => {
                tracing::error!(%handle, error = %Why::of(&error), "whether a writer is closed and their site gone is not known");
                Told::sorry()
            }
        }
    }
}
