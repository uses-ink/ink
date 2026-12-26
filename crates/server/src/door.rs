mod device;
mod keys;
mod passes;

pub(crate) use keys::Computer;

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};
use model::{Contact, Guess, Handle, HandleError, Visible, Why};
use russh::keys::PublicKey;
use tokio::sync::Notify;

use crate::crowd::Place;
use crate::error::{Error, SORRY};
use crate::github::{Github, Listed};
use crate::keys::{Account, Name};
use crate::pairs::{Pairs, Wait};
use crate::writers::{Code, Invite, WordsError, Writer, Writers};
use passes::Passes;

/// Where strangers become writers: they pick a name nobody has, and show an invite.
#[derive(Debug)]
pub struct Door {
    writers: Writers,
    github: Option<Github>,
    /// How often a name or an invite may be tried from one place: no invite is found by guessing, GitHub is not asked
    /// without end, and nobody uses up the tries of others.
    tries: DefaultKeyedRateLimiter<Place>,
    terms: Terms,
    /// Those who wait at it for the writer they say they are.
    pairs: Arc<Pairs>,
    /// The words that wait for a device of a writer.
    passes: Passes,
    /// Held while a writer's keys are counted and changed.
    changing: Mutex<()>,
    /// Told whenever a writer removes a key.
    removed: Notify,
}

/// What the host allows those who come in.
#[derive(Debug, Clone)]
pub struct Terms {
    /// How many names and invites may be tried from one place in a minute.
    pub tries: NonZeroU32,
    /// How many invites a new writer has to give.
    pub gifts: usize,
    /// The most keys one writer may have.
    pub keys: usize,
    /// Where to write to the host.
    pub contact: Option<Contact>,
}

/// Why someone does not get the name they want, or does not get in, as they are told it.
#[derive(Debug, thiserror::Error)]
pub enum Shut {
    /// The name is none.
    #[error("{0}")]
    Handle(#[from] HandleError),
    /// The name is another's.
    #[error("{0}")]
    Named(Error),
    /// Someone took the name while they looked for their invite.
    #[error("{0} was taken just now: start over with another name, your invite is still good")]
    Late(Handle),
    /// The key became someone's while they were asked.
    #[error("this key belongs to the site {0} now, so you have one already")]
    Known(Handle),
    /// The name is someone's on GitHub, who has other keys.
    #[error("github.com/{0} does not list this key: add it there if that is you, or pick another name")]
    Unlisted(Handle),
    /// GitHub does not answer, so a name may be someone's.
    #[error("github does not say whose name that is, so it cannot be yours yet: try again later")]
    Unknown,
    /// The code of a computer that waits is none.
    #[error("the code the other computer shows is {0}")]
    Code(WordsError),
    /// The invite is mistyped, does not exist, or not any more.
    #[error("that invite is mistyped, or used already: check it, or ask for another")]
    Uninvited,
    /// Nobody waits under that code.
    #[error("no computer waits for you with {0}: check the words, or start again on the new computer")]
    Alone(Code),
    /// The key of the computer that waits became someone's.
    #[error("the key of that computer belongs to the site {0} now, so it cannot be yours")]
    Elsewhere(Handle),
    /// The writer has all the keys they may have.
    #[error("you can have {0} computers at most: remove one first")]
    Many(usize),
    /// They would lock themselves out.
    #[error("that is the computer you are on: remove it from another one")]
    Used,
    /// The key they came with is no longer theirs.
    #[error("this computer was just removed: add it again from another computer of yours")]
    Out,
    /// They came with no key that anyone has here, and were told what to do.
    #[error("no account has your key")]
    Strange,
    /// They have not signed up in the time there is for it.
    #[error("signing up took too long: come back whenever you like")]
    Slow,
    /// The host closed them.
    #[error("this site is closed")]
    Closed,
    /// None of their computers is called that.
    #[error("you have no computer {}{}", Visible::line(&.0.written), .0.near.question().map(|q| format!(", {q}")).unwrap_or_default())]
    Foreign(Guess),
    /// Another of their computers is called that.
    #[error("another computer of yours is called {0}: pick another name")]
    Same(Name),
    /// Too many are tried.
    #[error("that was a lot of answers from your address: try again in a minute")]
    Busy,
    /// Something is wrong on this side.
    #[error("{}", SORRY)]
    Broken(exn::Exn<Error>),
}

impl Shut {
    /// Whether another answer could do better right now.
    #[must_use]
    pub fn again(&self) -> bool {
        !matches!(self, Self::Late(_) | Self::Known(_) | Self::Unknown | Self::Busy | Self::Broken(_))
    }
}

impl From<exn::Exn<Error>> for Shut {
    fn from(error: exn::Exn<Error>) -> Self {
        match &*error {
            Error::Named { .. } | Error::Reserved { .. } => Self::Named((*error).clone()),
            Error::Uninvited { .. } => Self::Uninvited,
            Error::Github { .. } => {
                tracing::warn!(error = %Why::of(&error), "nobody without a name on this server can take it now");
                Self::Unknown
            }
            Error::Closed { .. } => Self::Closed,
            Error::Stranger => Self::Out,
            Error::Taken { handle } => Self::Known(handle.clone()),
            _ => Self::Broken(error),
        }
    }
}

/// How a name stands for someone who wants it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// It is theirs on GitHub.
    Listed,
    /// Nobody has it there.
    Unclaimed,
    /// A writer has it here, who may be the same person at another computer.
    Kept,
}

impl Door {
    /// Where to write to the host, for one who can get no further by themselves.
    #[must_use]
    pub fn host(&self) -> &str {
        self.terms.contact.as_ref().map_or("whoever runs this server", Contact::written)
    }

    /// Whether a writer with so many computers can let in no more.
    pub(crate) fn full(&self, computers: usize) -> bool {
        computers >= self.terms.keys
    }

    /// A door that asks `github` about names if it is to ask anyone, on these terms.
    #[must_use]
    pub fn new(writers: Writers, github: Option<Github>, terms: Terms) -> Self {
        Self {
            writers,
            github,
            tries: RateLimiter::keyed(Quota::per_minute(terms.tries)),
            terms,
            pairs: Arc::default(),
            passes: Passes::default(),
            changing: Mutex::default(),
            removed: Notify::new(),
        }
    }

    /// The writers it leads to.
    #[must_use]
    pub fn writers(&self) -> &Writers {
        &self.writers
    }

    /// Done when a writer removes a key, maybe the one that whoever waits came in with.
    pub(crate) async fn removed(&self) {
        self.removed.notified().await;
    }

    /// Counts one more answer from there.
    ///
    /// # Errors
    /// When there were too many.
    pub(crate) fn hear(&self, from: Place) -> Result<(), Shut> {
        let heard = self.tries.check_key(&from).map_err(|_| Shut::Busy);
        self.tries.retain_recent();
        heard
    }

    /// Whether the owner of `key` can have a name. It blocks.
    ///
    /// # Errors
    /// Why not.
    pub fn name(&self, text: &str, key: &PublicKey) -> Result<(Handle, Standing), Shut> {
        let handle: Handle = text.parse()?;
        if let Err(error) = self.writers.free(&handle) {
            let kept = matches!(&*error, Error::Named { .. }) && !self.writers.closed(&handle)?;
            return if kept { Ok((handle, Standing::Kept)) } else { Err(error.into()) };
        }
        let Some(github) = &self.github else { return Ok((handle, Standing::Unclaimed)) };
        match github.ask(&handle)? {
            Listed::Nobody => Ok((handle, Standing::Unclaimed)),
            Listed::Keys(keys) if keys.iter().any(|theirs| theirs.key_data() == key.key_data()) => {
                Ok((handle, Standing::Listed))
            }
            Listed::Keys(_) => Err(Shut::Unlisted(handle)),
        }
    }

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
        self.writers.join(account, invite, self.terms.gifts, &mut rand::rng()).map_err(|error| match &*error {
            Error::Named { handle } => Shut::Late(handle.clone()),
            _ => error.into(),
        })
    }

    /// Lets someone with a proven key wait for the writer they say they are; `None` when no words can be made.
    #[must_use]
    pub(crate) fn wait(&self, account: Account) -> Option<Wait> {
        self.pairs.wait(account, &mut rand::rng())
    }
}
