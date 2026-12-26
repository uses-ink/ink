use std::sync::PoisonError;

use model::Handle;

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
            // It takes nothing more, and has folders open that are no more, should the host let them have the name again.
            *place = None;
            self.writers.leave(&desk.handle)
        });
        self.setups.lock().unwrap_or_else(PoisonError::into_inner).remove(&desk.handle);
        self.web.forget(&desk.handle);
        done.map(|()| true)
    }

    /// Whether a writer asked to leave, and is not gone altogether yet: their key is the last to go.
    pub fn leaving(&self, handle: &Handle) -> bool {
        let gone = tokio::task::block_in_place(|| self.writers.gone(handle));
        gone.is_ok_and(|gone| gone == Some(Gone::Left))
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
