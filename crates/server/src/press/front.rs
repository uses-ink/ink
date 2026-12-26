use std::sync::Arc;

use model::{Address, Handle, Why};
use tracing::Instrument as _;

use super::Press;
use crate::front::Proof;
use crate::kept::All;

impl Press {
    /// What proves writers' domains, when the host lets them have one.
    #[must_use]
    pub fn proof(&self) -> Option<&Arc<Proof>> {
        self.web.proof()
    }

    /// The writer's own domain their site is served at beside their handle, if one is. One that cannot be read is
    /// said to the log and left out.
    pub(crate) fn front(&self, handle: &Handle) -> Option<Address> {
        let name = self.proof()?.fronts.served(handle);
        let name = name.unwrap_or_else(|error| {
            tracing::error!(%handle, error = %Why::of(&error), "whether they have a domain is not known");
            None
        })?;
        self.domain.front(&name)
    }

    /// Where a writer's site is shown to be: at their own domain when they have one.
    #[must_use]
    pub(crate) fn shown(&self, handle: &Handle) -> Option<Address> {
        self.front(handle).or_else(|| self.address(handle))
    }

    /// Has a writer's site built again soon.
    pub(super) fn rebuild(&self, handle: &Handle) {
        let Some(proof) = self.proof() else { return };
        if let Err(error) = proof.fronts.due(handle, proof.now()) {
            tracing::error!(%handle, error = %Why::of(&error), "a site keeps the address it had");
        }
        self.ahead.notify_one();
    }

    /// Looks at one writer's domain now, and has the sites that changes built again.
    pub(crate) async fn look(&self, handle: &Handle) {
        let Some(proof) = self.proof() else { return };
        match proof.look(handle).await {
            Ok(changed) if !changed.is_empty() => self.ahead.notify_one(),
            Ok(_) => {}
            Err(error) => {
                tracing::error!(%handle, error = %Why::of(&error), "a domain could not be looked at");
            }
        }
    }

    /// Looks at every domain now and then, until `stop`. One that was just asked for is left alone at first: a resolver
    /// asked before the record is there remembers that for a long while.
    pub async fn watch(self: Arc<Self>, stop: impl Future<Output = ()>) {
        let Some(proof) = self.proof().cloned() else { return };
        let mut stop = std::pin::pin!(stop);
        loop {
            tokio::select! { () = &mut stop => return, () = tokio::time::sleep(proof.rules.every) => {} }
            let listed = tokio::task::block_in_place(|| proof.fronts.list());
            let listed = listed.unwrap_or_else(|error| {
                tracing::error!(error = %Why::of(&error), "which domains there are is not known");
                All::default()
            });
            for error in &listed.bad {
                tracing::error!(error = %Why::of(error), "whether this writer has a domain is not known");
            }
            for (handle, tie) in listed.there {
                let settled = proof.now().duration_since(tie.since).unsigned_abs() >= proof.rules.every;
                if tie.idle().is_some_and(|_| !settled) {
                    continue;
                }
                tokio::select! {
                    () = &mut stop => return,
                    () = self.look(&handle).instrument(tracing::error_span!("domains")) => {}
                }
            }
        }
    }
}
