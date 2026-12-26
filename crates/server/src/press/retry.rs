//! A build that failed, and whether to have another try.

use std::sync::Arc;

use disk::Held;
use model::{Order, Why};

use super::bench::Seat;
use super::hand::Done;
use super::{Desk, Press};
use crate::error::Error;

impl Press {
    /// How often a folder may be replaced under one build before the build leaves it to the next.
    const REPLACED: u32 = 3;

    /// What a build that failed with this seat teaches, and whether another could do better: one that holds on to what
    /// earlier builds left, or has less memory than it may, may fail for that alone.
    pub(super) fn worth(&self, desk: &Desk, seat: &Seat, held: Held, error: &Error) -> bool {
        // Most likely it had too little memory, which ends it without a word of its own.
        if matches!(error, Error::Crash) {
            desk.need.short(seat.bytes(), held, seat.hand.lasting);
        }
        (seat.hand.lasting || seat.bytes() < self.worker.memory) && !matches!(error, Error::Slow { .. })
    }

    /// Has the hand build. One that fails and is [worth](Self::worth) another try is tried once more with one that knows
    /// nothing and has all it may. `None` when an undo replaced the folder so often that the build of the last one, which
    /// waits for this turn, is to take over.
    pub(super) async fn made(
        &self,
        desk: &Arc<Desk>,
        order: &Order,
        mut seat: Seat,
        held: Held,
    ) -> exn::Result<Option<(Done, Seat)>, Error> {
        let (mut replaced, mut all) = (0, false);
        loop {
            let error = match seat.hand.build(order).await {
                Ok(done) => return Ok(Some((done, seat))),
                Err(error) => error,
            };
            // An undo put another folder in the place of the one it may read. That is nobody's failure, unless it took
            // too long: that would hold a turn of all writers for as often as someone undoes.
            // It waits for an undo that is under way, which may itself wait for the host.
            let folder = tokio::task::block_in_place(|| desk.inbox.id());
            let undone = seat.given.folder != folder && !matches!(*error, Error::Slow { .. });
            let again = !undone && !all && self.worth(desk, &seat, held, &error);
            let lasting = seat.hand.lasting;
            seat.clear().await;
            if undone {
                replaced += 1;
                if replaced == Self::REPLACED {
                    tracing::info!(handle = %desk.handle, replaced, "a folder keeps being undone, and the next build takes it");
                    return Ok(None);
                }
                tracing::info!(handle = %desk.handle, "a folder was undone while it was read, and is built anew");
            } else if again {
                tracing::warn!(handle = %desk.handle, error = %Why::of(&error), "a build failed, and starts anew with more memory");
                all = true;
            } else {
                return Err(error);
            }
            let bytes = if all { self.worker.memory } else { desk.need.of(held) };
            seat = self.seat(desk, bytes, lasting && !all).await?;
        }
    }
}
