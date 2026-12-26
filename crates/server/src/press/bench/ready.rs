//! Who is done, and stays for the next build of the same writer.

use std::sync::Arc;
use std::time::Duration;

use model::Handle;
use tokio::time::Instant;

use super::{Bench, Seat};

impl Seat {
    /// Whether all its threads together were at work for as long as a build may take, though nobody asked for one, or it is
    /// gone. To wait takes nothing.
    fn busy(&self) -> bool {
        self.hand.spent().is_none_or(|spent| spent.saturating_sub(self.spent) >= self.hand.time)
    }
}

impl Bench {
    /// What one that is ready may take beside what it holds, to hear that it is wanted.
    const SLACK: u64 = 4 << 20;

    /// Keeps who is done ready for the next build of the same writer, unless someone waits for memory.
    pub async fn keep(self: &Arc<Self>, mut seat: Seat) {
        if let Some(usage) = seat.hand.usage() {
            let bytes = usage.now.saturating_add(Self::SLACK);
            if bytes < seat.lease.bytes() && seat.hand.limit(bytes) {
                self.ledger.resize(&mut seat.lease, bytes);
            }
        }
        let Some(spent) = seat.hand.spent() else {
            seat.clear().await;
            return;
        };
        let (handle, since, time) = (seat.desk.handle.clone(), Instant::now(), seat.hand.time);
        let refused = {
            let mut seats = self.seats();
            if seats.wanted > 0 || !self.lasts() {
                Some(seat)
            } else {
                seats.ready.push_back(Seat { since, spent, ..seat });
                None
            }
        };
        if let Some(seat) = refused {
            seat.clear().await;
            return;
        }
        let bench = Arc::clone(self);
        tokio::spawn(async move { bench.watch(&handle, since, time).await });
    }

    /// Ends who is ready `since` then, once that was for as long as it may be, or it is at work. It is looked at each time
    /// one thread may have been at work for all of the `time` that a build may take.
    async fn watch(&self, handle: &Handle, since: Instant, time: Duration) {
        loop {
            tokio::time::sleep(time.min(self.ready.saturating_sub(since.elapsed()))).await;
            let over = {
                let mut seats = self.seats();
                let known = |seat: &Seat| seat.desk.handle == *handle && seat.since == since;
                let Some(at) = seats.ready.iter().position(known) else { return };
                let busy = seats.ready.get(at).is_some_and(Seat::busy);
                if busy {
                    tracing::warn!(%handle, "a build that was done went on working, or is gone");
                }
                if busy || since.elapsed() >= self.ready { seats.ready.remove(at) } else { None }
            };
            if let Some(seat) = over {
                return seat.clear().await;
            }
        }
    }
}
