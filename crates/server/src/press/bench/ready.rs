//! Who is done, and stays for the next build of the same writer.

use std::sync::Arc;
use std::time::Duration;

use model::Handle;
use tokio::time::Instant;

use super::{Bench, Seat};

impl Seat {
    /// Whether it was at work though nobody asked it to be, or is gone.
    fn busy(&self) -> bool {
        self.hand.spent().is_none_or(|spent| spent.saturating_sub(self.spent) > Bench::IDLE)
    }
}

impl Bench {
    /// What one that is ready may take beside what it holds, to hear that it is wanted.
    const SLACK: u64 = 4 << 20;
    /// The most one that is ready may be at work, all its threads together. To wait takes nothing: this is for what it puts
    /// away after its last answer.
    const IDLE: Duration = Duration::from_millis(200);
    /// How often it is looked at for that.
    const LOOK: Duration = Duration::from_secs(1);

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
        let (handle, since) = (seat.desk.handle.clone(), Instant::now());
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
        tokio::spawn(async move { bench.watch(&handle, since).await });
    }

    /// Ends who is ready `since` then, once that was for as long as it may be, or it is at work.
    async fn watch(&self, handle: &Handle, since: Instant) {
        loop {
            tokio::time::sleep(Self::LOOK.min(self.ready)).await;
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
