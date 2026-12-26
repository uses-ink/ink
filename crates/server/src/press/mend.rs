use std::sync::Arc;

use model::Handle;

use super::Press;

impl Press {
    /// Builds again each site that a reader finds broken.
    pub(super) async fn mend(self: Arc<Self>) {
        loop {
            for handle in self.web.broken().await {
                self.restore(&handle).await;
            }
        }
    }

    async fn restore(self: &Arc<Self>, handle: &Handle) {
        tracing::warn!(%handle, "a site is broken, and is built again");
        // A builder that waits still holds what was there, and would see no change.
        if let Ok(desk) = tokio::task::block_in_place(|| self.desk(handle)) {
            let _turn = desk.turn.lock().await;
            self.bench.dismiss(handle).await;
        }
        self.relight(handle).await;
    }
}
