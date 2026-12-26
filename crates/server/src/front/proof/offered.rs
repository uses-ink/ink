//! What is served, as the host's rules have it now: a kind of name that is switched off is served no more from the
//! start, whether or not its books say so yet.

use model::{Front, Handle};

use super::Proof;
use crate::error::Error;

impl Proof {
    pub(super) fn takes(&self, name: &Front) -> bool {
        self.rules.bare || !name.bare()
    }

    /// The name a writer's site is served at.
    pub(crate) fn served(&self, handle: &Handle) -> Option<Front> {
        self.fronts.named(handle).filter(|name| self.takes(name))
    }

    /// Whose site is asked for at a name, and the name the asker is to be sent to when it is the other of a pair.
    pub(crate) fn whose(&self, name: &Front) -> exn::Result<Option<(Handle, Option<Front>)>, Error> {
        if !self.takes(name) {
            return Ok(None);
        }
        let found = self.fronts.whose(name)?;
        let found = found.filter(|(_, onto)| onto.as_ref().is_none_or(|onto| self.takes(onto)));
        // One who is closed or left has no domain, though theirs could not be freed yet: a stranger is not to tell.
        match found {
            Some((handle, onto)) => Ok((!self.fronts.gone(&handle)?).then_some((handle, onto))),
            None => Ok(None),
        }
    }
}
