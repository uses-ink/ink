//! How the connections that are kept open end when the server stops.

use tokio::sync::Semaphore;
use tokio::time::sleep;

use super::Ssh;

impl Ssh {
    /// Done once the server stops and nothing runs on any of the channels there is `room` for: a connection that is kept
    /// open would hold up the stop, and nothing would ever end it.
    pub(super) async fn parted(&self, room: &Semaphore) {
        self.stop.cancelled().await;
        let all = u32::try_from(self.pace.channels).unwrap_or(u32::MAX);
        loop {
            // Never closed, and given back at once.
            drop(room.acquire_many(all).await);
            sleep(self.pace.quiet).await;
            if room.available_permits() == self.pace.channels {
                return;
            }
        }
    }
}
