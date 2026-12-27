//! Who may stay connected.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use model::Why;
use tokio::task::block_in_place;
use tokio::time::Instant;

use super::Ssh;
use super::session::Known;
use crate::crowd::Seat;
use crate::door::Shut;
use crate::error::Error;
use crate::keys::Account;
use crate::writers::Gone;

/// One connection, as long as it lasts.
pub(super) struct Stay {
    known: Arc<OnceLock<Known>>,
    seat: Arc<Seat>,
    came: Instant,
    /// The account of one who signed up on it.
    joined: Option<Account>,
    /// When it was first seen that they left.
    left: Option<Instant>,
}

impl Stay {
    /// How often it is looked at: the host's commands are other programs, and say nothing to this one.
    pub(super) const LOOK: Duration = Duration::from_secs(1);

    /// The connection of whoever is `known` once they are, from now on.
    pub(super) fn new(known: Arc<OnceLock<Known>>, seat: Arc<Seat>) -> Self {
        Self { known, seat, came: Instant::now(), joined: None, left: None }
    }

    /// Whether they may stay: a writer as long as the key they came with is theirs, a stranger as long as it takes to sign
    /// up, or to be told what to do.
    ///
    /// # Errors
    /// Why not, as they are told it.
    pub(super) fn look(&mut self, ssh: &Ssh) -> Result<(), Shut> {
        let writers = ssh.door.writers();
        let account = match self.known.get() {
            None if self.came.elapsed() < ssh.pace.greeting => return Ok(()),
            None => return Err(Shut::Strange),
            Some(Known::Writer(account)) => account,
            Some(Known::Guest(key, guest)) => {
                if self.joined.is_none() {
                    let handle = block_in_place(|| writers.keys().find(key))?;
                    self.joined = handle.map(|handle| Account { handle, key: key.clone() });
                    if let Some(account) = &self.joined {
                        self.seat.seats(&account.handle);
                        // For the next who wants to sign up.
                        guest.leave();
                    }
                }
                match &self.joined {
                    Some(account) => account,
                    None if self.came.elapsed() < ssh.pace.joining => return Ok(()),
                    None => return Err(Shut::Slow),
                }
            }
        };
        let Err(why) = block_in_place(|| writers.stands(account)) else { return Ok(()) };
        if block_in_place(|| writers.gone(&account.handle))? == Some(Gone::Left) {
            // They can do nothing more, and are still being told goodbye.
            if self.left.get_or_insert_with(Instant::now).elapsed() < ssh.pace.greeting {
                return Ok(());
            }
        } else if matches!(*why, Error::Closed { .. }) {
            block_in_place(|| ssh.press.ask(&account.handle));
        } else if !matches!(*why, Error::Stranger) {
            tracing::error!(handle = %account.handle, error = %Why::of(&why), "whether a key is good still is not known");
        }
        Err(why.into())
    }
}
