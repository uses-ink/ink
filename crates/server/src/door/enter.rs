use std::sync::PoisonError;

use model::Handle;

use super::{Door, Shut};
use crate::error::Error;
use crate::keys::Account;
use crate::writers::{Invite, Writer};

/// Coming in by an invite.
impl Door {
    /// Takes the first invite in a line that lets somebody in, and says whose it is. It blocks.
    ///
    /// # Errors
    /// Why it lets nobody in.
    pub fn giver(&self, text: &str) -> Result<(Invite, Option<Handle>), Shut> {
        for invite in Invite::all_in(text) {
            match self.writers.giver(&invite).map_err(Shut::from) {
                Ok(from) => return Ok((invite, from)),
                Err(Shut::Uninvited) => {}
                Err(shut) => return Err(shut),
            }
        }
        Err(Shut::Uninvited)
    }

    /// Makes them a writer. It blocks.
    ///
    /// # Errors
    /// When someone was faster.
    pub fn enter(&self, account: &Account, invite: &Invite) -> Result<Writer, Shut> {
        let _joining = self.joining.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(from) = self.writers.giver(invite)?
            && self.grown(&from)?
        {
            return Err(Shut::Grown(self.host().to_owned()));
        }
        self.writers.join(account, invite, self.terms.gifts, &mut rand::rng()).map_err(|error| match &*error {
            Error::Named { handle } => Shut::Late(handle.clone()),
            _ => error.into(),
        })
    }

    /// Whether this writer's invites let nobody in, for as many as may came by the one they follow from. It blocks.
    ///
    /// # Errors
    /// When that cannot be read.
    pub(crate) fn grown(&self, giver: &Handle) -> exn::Result<bool, Error> {
        Ok(self.writers.together(giver)? >= self.terms.names)
    }
}
