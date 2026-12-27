use std::collections::BTreeSet;
use std::sync::Arc;

use model::Handle;
use tokio::task::JoinSet;
use tracing::Instrument as _;

use super::Press;

impl Press {
    /// Builds again each site that a reader finds broken, however long another takes. One that is found broken while it is built
    /// is left to that build: whoever reads it next finds out whether it helped.
    pub(super) async fn mend(self: Arc<Self>) {
        let (mut under, mut whose) = (JoinSet::new(), BTreeSet::new());
        loop {
            let found = tokio::select! {
                Some(done) = under.join_next() => {
                    match done {
                        Ok(handle) => drop(whose.remove(&handle)),
                        // Whose it was is not known: they are asked for again once a reader comes.
                        Err(error) => {
                            tracing::error!(%error, "a broken site was not built again");
                            under.shutdown().await;
                            whose.clear();
                        }
                    }
                    continue;
                }
                found = self.web.broken() => found,
            };
            for handle in found {
                if whose.insert(handle.clone()) {
                    let press = Arc::clone(&self);
                    under.spawn(async move { press.restore(handle).await }.in_current_span());
                }
            }
        }
    }

    async fn restore(self: &Arc<Self>, handle: Handle) -> Handle {
        tracing::warn!(%handle, "a site is broken, and is built again");
        // A builder that waits still holds what was there, and would see no change.
        if let Ok(desk) = tokio::task::block_in_place(|| self.desk(&handle)) {
            let _turn = desk.turn.lock().await;
            self.bench.dismiss(&handle).await;
        }
        self.relight(&handle).await;
        handle
    }
}
