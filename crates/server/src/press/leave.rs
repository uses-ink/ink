use std::sync::{Arc, PoisonError};

use model::{Handle, Why};

use super::desk::Setup;
use super::{Desk, Press};
use crate::error::Error;
use crate::keys::Account;
use crate::writers::Gone;

impl Press {
    /// Deletes a writer and all they have here, once their build is done; `false` while a push of theirs comes in.
    ///
    /// # Errors
    /// When the key they came with is not theirs any more, or something could not be deleted. They can try again then.
    pub async fn leave(&self, desk: &Desk, account: &Account) -> exn::Result<bool, Error> {
        let Some(_repo) = desk.repo.try_enter() else { return Ok(false) };
        // The first thing done, and the last that can be refused: a key that was just removed takes nothing with it.
        tokio::task::block_in_place(|| self.writers.quit(account))?;
        // Or what their other sessions still send, and pictures that are shrunk, would be in the way of deleting it.
        desk.shut();
        let _shrinking = desk.photos.turn().await;
        let _turn = desk.turn.lock().await;
        self.bench.dismiss(&desk.handle).await;
        let done = tokio::task::block_in_place(|| {
            let setup = self.setup(&desk.handle);
            // Held meanwhile, or one that is set up now would make their folder anew.
            let mut place = setup.desk.lock().unwrap_or_else(PoisonError::into_inner);
            // It has folders open that are no more, should the host let them have the name again. Another session may have had
            // it set up since theirs was shut.
            if let Some(desk) = place.take() {
                desk.shut();
            }
            self.writers.leave(&desk.handle)
        });
        self.tidy(&desk.handle);
        self.web.forget(&desk.handle);
        done.map(|()| true)
    }

    /// The end of a session at this desk. Where its writer is gone, the others that are open give no new name to
    /// anything from now on, and what they all wrote where the folder went is taken off the disk.
    pub fn goodbye(&self, desk: &Desk) {
        tokio::task::block_in_place(|| match self.writers.closed(&desk.handle) {
            Ok(false) => {}
            Ok(true) => {
                desk.shut();
                if let Err(error) = self.layout.clear() {
                    tracing::warn!(handle = %desk.handle, error = %Why::of(&error), "not all is off the disk yet");
                }
            }
            Err(error) => {
                tracing::error!(handle = %desk.handle, error = %Why::of(&error), "whether they are gone is not known");
            }
        });
    }

    /// Forgets what there was for a writer, unless someone has it: they would have a desk, and the next to come another.
    fn tidy(&self, handle: &Handle) {
        let mut setups = self.setups.lock().unwrap_or_else(PoisonError::into_inner);
        // Nobody gets it but with this lock, so whoever is not counted now does not come.
        let idle = |setup: &Arc<Setup>| {
            Arc::strong_count(setup) == 1 && setup.desk.try_lock().is_ok_and(|desk| desk.is_none())
        };
        if setups.get(handle).is_some_and(idle) {
            setups.remove(handle);
        }
    }

    /// Whether a writer asked to leave, and is not gone altogether yet: their key is the last to go.
    pub fn leaving(&self, handle: &Handle) -> bool {
        let gone = tokio::task::block_in_place(|| self.writers.gone(handle));
        let gone = gone.unwrap_or_else(|error| {
            tracing::error!(%handle, error = %Why::of(&error), "whether they are leaving is not known");
            None
        });
        gone == Some(Gone::Left)
    }

    /// Deletes what is left of one who is [`leaving`](Self::leaving).
    ///
    /// # Errors
    /// As [`leave`](Self::leave).
    pub fn leave_again(&self, handle: &Handle) -> exn::Result<(), Error> {
        tokio::task::block_in_place(|| self.writers.finish(handle))
    }

    /// Makes sure that a writer is not gone: their connection may be open still, and would make their folders anew.
    pub(super) fn here(&self, handle: &Handle) -> exn::Result<(), Error> {
        if self.writers.closed(handle)? {
            exn::bail!(Error::Closed { handle: handle.clone() });
        }
        Ok(())
    }
}
