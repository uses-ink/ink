mod look;
mod settle;
#[cfg(test)]
mod tests;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use model::{Address, Front, FrontError, Handle};

use super::{Dns, Fronts, Tie};
use crate::error::Error;

/// What the host allows of writers' domains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// The account the certificates are made under, for the CAA record.
    pub account: Option<String>,
    /// The name the certificate authority answers to in a CAA record.
    pub issuer: String,
    /// The most names served in all.
    pub most: usize,
    /// The most new names one writer may have served in a week.
    pub weekly: usize,
    /// How often each name is looked at.
    pub every: Duration,
    /// How long a served name may be wrong before it goes quiet.
    pub patience: Duration,
    /// How long a name that is not served is kept for its writer.
    pub grace: Duration,
}

/// Why a name is not taken.
#[derive(Debug, thiserror::Error)]
pub enum Turned {
    /// It is no name ink shows a site at.
    #[error(transparent)]
    Name(#[from] FrontError),
    /// The host blocked it.
    #[error("this server does not take {0}: write to whoever runs it")]
    Blocked(String),
    /// Something broke here.
    #[error("something broke on this side; nothing was changed")]
    Broken(exn::Exn<Error>),
}

impl From<exn::Exn<Error>> for Turned {
    fn from(error: exn::Exn<Error>) -> Self {
        Self::Broken(error)
    }
}

/// Which names writers have, and whether they still hold them: all looks in the DNS go through this.
#[derive(Debug)]
pub struct Proof {
    /// What is kept of them.
    pub fronts: Fronts,
    /// Where ink is.
    ink: Address,
    /// What the host allows.
    pub rules: Rules,
    dns: Arc<dyn Dns>,
    clock: fn() -> Timestamp,
    /// Held while what is kept changes on the strength of a look.
    change: Mutex<()>,
}

impl Proof {
    /// For the ink at `ink`, which asks `dns` and takes the time from `clock`.
    #[must_use]
    pub fn new(fronts: Fronts, ink: Address, rules: Rules, dns: Arc<dyn Dns>, clock: fn() -> Timestamp) -> Self {
        Self { fronts, ink, rules, dns, clock, change: Mutex::default() }
    }

    /// What time it is.
    #[must_use]
    pub fn now(&self) -> Timestamp {
        (self.clock)()
    }

    /// What a writer's name has to lead to: their handle under ink's domain.
    #[must_use]
    pub fn target(&self, handle: &Handle) -> String {
        self.ink.under(handle).map_or_else(|| self.ink.name(), |site| site.name())
    }

    /// The CAA record that lets this server's account make certificates, when the host said which that is.
    #[must_use]
    pub fn caa(&self) -> String {
        let account = self.rules.account.as_ref().map(|account| format!("; accounturi={account}")).unwrap_or_default();
        format!("0 issue \"{}{account}\"", self.rules.issuer)
    }

    /// Notes that a writer wants their site at a name, in place of any other. Nothing is looked up: a resolver asked
    /// before the record is there remembers that for a long while. The name they had, when it was served and is no more.
    ///
    /// # Errors
    /// When the name is not taken, or nothing can be written.
    pub fn add(&self, handle: &Handle, text: &str) -> Result<(Front, Option<Front>), Turned> {
        let name: Front = text.parse()?;
        name.outside(&self.ink)?;
        if self.fronts.blocked(&name)? {
            return Err(Turned::Blocked(name.to_string()));
        }
        let _change = self.change.lock().unwrap_or_else(PoisonError::into_inner);
        let mut book = self.fronts.book(handle)?;
        if book.tie.as_ref().is_some_and(|tie| tie.name == name) {
            return Ok((name, None));
        }
        let left = self.fronts.served(handle)?;
        if let Some(old) = &book.tie {
            self.fronts.let_go(&old.name, handle)?;
        }
        book.tie = Some(Tie::new(name.clone(), self.now()));
        self.fronts.keep(handle, &book)?;
        if left.is_some() {
            self.fronts.due(handle, self.now())?;
        }
        Ok((name, left))
    }

    /// Gives a writer's name back; what it was.
    ///
    /// # Errors
    /// When nothing can be written.
    pub fn remove(&self, handle: &Handle) -> exn::Result<Option<Tie>, Error> {
        let _change = self.change.lock().unwrap_or_else(PoisonError::into_inner);
        let served = self.fronts.served(handle)?.is_some();
        let tie = self.fronts.drop_tie(handle)?;
        if served {
            self.fronts.due(handle, self.now())?;
        }
        Ok(tie)
    }
}
