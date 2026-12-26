use std::sync::Arc;
use std::time::Duration;

use futures_util::stream::{self, StreamExt as _};
use model::{Address, Handle, Why};
use tracing::Instrument as _;

use super::Press;
use crate::error::Error;
use crate::front::Proof;
use crate::kept::All;

impl Press {
    /// The most writers whose domains are looked at at once, so that one slow zone holds up few.
    const LOOKS: usize = 8;

    /// What proves writers' domains, when the host lets them have one.
    #[must_use]
    pub fn proof(&self) -> Option<&Arc<Proof>> {
        self.web.proof()
    }

    /// The writer's own domain their site is served at beside their handle, if one is. One that cannot be read is
    /// said to the log and left out.
    pub(crate) fn front(&self, handle: &Handle) -> Option<Address> {
        let name = self.proof()?.served(handle)?;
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
    ///
    /// # Errors
    /// When what is kept of it cannot be read or written: it stands as it did, whatever the DNS says.
    pub(crate) async fn look(&self, handle: &Handle) -> exn::Result<(), Error> {
        let Some(proof) = self.proof() else { return Ok(()) };
        self.changed(proof.look(handle, Duration::ZERO).await)
    }

    /// Has the sites a look changed built again.
    fn changed(&self, looked: exn::Result<Vec<Handle>, Error>) -> exn::Result<(), Error> {
        if !looked?.is_empty() {
            self.ahead.notify_one();
        }
        Ok(())
    }

    /// Says to the log that a domain could not be looked at, where nobody waits to hear it.
    fn missed(handle: &Handle, looked: exn::Result<(), Error>) {
        if let Err(error) = looked {
            tracing::error!(%handle, error = %Why::of(&error), "a domain could not be looked at");
        }
    }

    /// Looks at every domain, a few writers at a time, leaving alone those asked for less than `young` ago.
    async fn prove(&self, young: Duration) {
        let Some(proof) = self.proof() else { return };
        let listed = tokio::task::block_in_place(|| proof.fronts.writers());
        let listed = listed.unwrap_or_else(|error| {
            tracing::error!(error = %Why::of(&error), "which domains there are is not known");
            All::default()
        });
        for error in &listed.bad {
            tracing::error!(error = %Why::of(error), "whether this writer has a domain is not known");
        }
        let looks = stream::iter(listed.there).for_each_concurrent(Self::LOOKS, |handle| async move {
            let looked = async { self.changed(proof.look(&handle, young).await) };
            Self::missed(&handle, looked.instrument(tracing::error_span!("domains")).await);
        });
        looks.await;
    }

    /// Looks at every domain at once, then now and then, until `stop`. From the call on, and so before anything that is
    /// polled beside it answers, a domain that was served waits for its own first look.
    ///
    /// # Errors
    /// When which domains there are cannot be read: none may be answered for then.
    pub fn watch(self: Arc<Self>, stop: impl Future<Output = ()>) -> exn::Result<impl Future<Output = ()>, Error> {
        let doubted = match self.proof() {
            Some(proof) => Some((Arc::clone(proof), proof.doubt()?)),
            None => None,
        };
        Ok(async move {
            let Some((proof, doubted)) = doubted else { return };
            let looks = async {
                // All together, however many: one whose DNS never answers holds up no other.
                let first = stream::iter(doubted).for_each_concurrent(None, |handle| {
                    let (press, proof) = (&self, &proof);
                    async move {
                        Self::missed(&handle, press.changed(proof.first(&handle).await));
                    }
                });
                first.await;
                self.prove(Duration::ZERO).await;
                loop {
                    tokio::time::sleep(proof.rules.every).await;
                    // One that was just asked for is left alone at first: a resolver asked before the record is there
                    // remembers that for a long while.
                    self.prove(proof.rules.every).await;
                }
            };
            tokio::select! { () = stop => {}, () = looks => {} }
        })
    }
}
