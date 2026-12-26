mod first;
mod keep;
mod look;
mod offered;
mod settle;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use model::{Address, Front, FrontError, Handle};

use super::{Dns, Fronts, Record, State, Tie};
use crate::error::Error;

/// What the host allows of writers' domains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// Whether a bare name is taken, which promises that this machine keeps its addresses.
    pub bare: bool,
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
    /// The longest one look at one name may take.
    pub wait: Duration,
}

/// Why a name is not taken.
#[derive(Debug, thiserror::Error)]
pub enum Turned {
    /// It is no name ink shows a site at.
    #[error(transparent)]
    Name(#[from] FrontError),
    /// The host blocked it.
    #[error("this server does not take {0}")]
    Blocked(String),
    /// The writer was closed while they asked.
    #[error("this site is closed")]
    Gone,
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
    /// Whose domain is still to be looked at since the server started.
    doubted: Mutex<BTreeSet<Handle>>,
}

impl Proof {
    /// The usual [`Rules::wait`]: a resolver gives up on a server in less, and a zone that is slow on purpose holds
    /// nobody longer.
    pub const WAIT: Duration = Duration::from_secs(10);

    /// For the ink at `ink`, which asks `dns` and takes the time from `clock`.
    #[must_use]
    pub fn new(fronts: Fronts, ink: Address, rules: Rules, dns: Arc<dyn Dns>, clock: fn() -> Timestamp) -> Self {
        Self { fronts, ink, rules, dns, clock, doubted: Mutex::default() }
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

    /// The CAA record that lets this server's account make certificates.
    #[must_use]
    pub fn caa(&self) -> String {
        let account = self.rules.account.as_ref().map(|account| format!("; accounturi={account}")).unwrap_or_default();
        format!("0 issue \"{}{account}\"", self.rules.issuer)
    }

    /// The records that make a name a writer's. A bare one gets no CAA from the host, as one behind a CNAME does, so it
    /// is offered its own, when the host said under which account certificates are made.
    #[must_use]
    pub fn records(&self, handle: &Handle, name: &Front) -> Vec<Record> {
        let target = self.target(handle);
        if !name.bare() {
            return vec![Record::cname(name, &target)];
        }
        let caa = self.rules.account.is_some().then(|| Record::caa(name, &self.caa()));
        let twin = name.twin().map(|twin| Record::cname(&twin, &target));
        Record::bare(name, &target).into_iter().chain(twin).chain(caa).collect()
    }

    /// The addresses of this server, for a form that takes no ALIAS; none when the DNS does not say.
    pub async fn addresses(&self, handle: &Handle) -> Vec<IpAddr> {
        let target = self.target(handle);
        let found = tokio::time::timeout(self.rules.wait, self.dns.addresses(&target)).await;
        found.ok().and_then(Result::ok).unwrap_or_default()
    }

    /// Notes that a writer wants their site at a name. Nothing is looked up: a resolver asked before the record is there
    /// remembers that for a long while. One that is served stays until the new one is proven, and is returned.
    ///
    /// # Errors
    /// When the name is not taken, or nothing can be written.
    pub fn add(&self, handle: &Handle, text: &str) -> Result<(Front, Option<Front>), Turned> {
        let name: Front = text.parse()?;
        name.outside(&self.ink)?;
        if name.bare() && !self.rules.bare {
            return Err(FrontError::Bare(name.to_string()).into());
        }
        let _change = self.fronts.change()?;
        if self.fronts.blocked(&name)? {
            return Err(Turned::Blocked(name.to_string()));
        }
        if self.fronts.gone(handle)? {
            return Err(Turned::Gone);
        }
        let mut book = self.fronts.book(handle)?;
        let fresh = Tie::new(name.clone(), self.now());
        let stays = match &book.tie {
            Some(tie) if tie.name == name && tie.state != State::Taken => {
                book.next = None;
                None
            }
            Some(tie) if tie.state == State::Live => {
                let stays = tie.name.clone();
                if book.next.as_ref().is_none_or(|next| next.name != name || next.state == State::Taken) {
                    book.next = Some(fresh);
                }
                Some(stays)
            }
            old => {
                if let Some(old) = old {
                    self.fronts.drop_names(handle, old)?;
                }
                (book.tie, book.next) = (Some(fresh), None);
                None
            }
        };
        self.fronts.keep(handle, &book)?;
        Ok((name, stays))
    }

    /// Gives a writer's name back: the one they wished for beside a served one when it is named, else all they have.
    /// What the first of them was, and whether the site moved.
    ///
    /// # Errors
    /// When nothing can be written.
    pub fn remove(&self, handle: &Handle, name: Option<&str>) -> exn::Result<Option<(Tie, bool)>, Error> {
        let _change = self.fronts.change()?;
        let served = self.fronts.served(handle)?.is_some();
        let mut book = self.fronts.book(handle)?;
        let named = name.map(|name| name.parse::<Front>().ok());
        let is = |tie: &Tie| named.as_ref().is_some_and(|named| named.as_ref() == Some(&tie.name));
        if book.next.as_ref().is_some_and(is) {
            let next = book.next.take();
            self.fronts.keep(handle, &book)?;
            return Ok(next.map(|next| (next, false)));
        }
        // One that is named must be theirs: a slip must not take another down.
        let Some(tie) = book.tie.take_if(|tie| name.is_none() || is(tie)) else { return Ok(None) };
        self.fronts.drop_names(handle, &tie)?;
        book.next = None;
        self.fronts.keep(handle, &book)?;
        if served {
            self.fronts.due(handle, self.now())?;
        }
        Ok(Some((tie, served)))
    }
}
