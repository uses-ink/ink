use model::{Gate, Handle, Why};
use russh::keys::PublicKey;
use russh::server::{Auth, PublicKeyOffer};
use tokio::task::block_in_place;

use super::{Known, Session, Shown, Who};
use crate::door::Shut;
use crate::keys::{Account, Keys};
use crate::writers::Pass;

/// Who gets in, by the key they show and sign with.
impl Session {
    /// A key no one has is refused, so that a client with several goes on to the next, unless they came to sign up or
    /// with a good word. One who signs without having asked comes by here too.
    pub(super) fn offered(&mut self, user: &str, offer: PublicKeyOffer<'_>) -> Auth {
        // They go on, to be told what to do, but no more is looked up for them.
        if self.offers >= self.ssh.pace.keys {
            return Auth::reject();
        }
        self.offers += 1;
        if Shown::forged(offer.algorithm) {
            if let Who::Stranger(shown) = &mut self.who {
                shown.old = true;
            }
            return Auth::reject();
        }
        // A key that has a site goes there whatever the user name says, so only another is measured against words. The first
        // key will do for one who signs up, and is theirs once they have signed with it.
        if self.whose(offer.public_key).is_some() || user == Gate::JOIN || self.worded(user, offer.public_key) {
            return Auth::Accept;
        }
        if let Who::Stranger(shown) = &mut self.who {
            shown.keys.push(Keys::print(offer.public_key));
        }
        Auth::reject()
    }

    /// What one is who has signed with this key.
    pub(super) fn signed(&mut self, user: &str, key: &PublicKey) -> Auth {
        let mut found = self.whose(key);
        // Not when the key could not be looked up: it may have a site.
        if found.is_none() && self.who != Who::Lost {
            if let Some(who) = self.redeem(user, key) {
                self.who = who;
                return Auth::Accept;
            }
            // Another line of the same device may have used the word up just now, and so brought the key in.
            found = self.whose(key);
        }
        let Some(handle) = found else {
            if user != Gate::JOIN || self.who == Who::Lost {
                return Auth::reject();
            }
            // Told so once inside, and gone after the greeting as any stranger.
            self.who = match self.ssh.guests.seat(self.from) {
                Some(seat) => {
                    self.known.get_or_init(|| Known::Guest(key.clone(), seat));
                    Who::Guest(key.clone(), self.from)
                }
                None => Who::Late,
            };
            return Auth::Accept;
        };
        let account = Account { handle, key: key.clone() };
        self.who = Who::signed(&account);
        self.known.get_or_init(|| Known::Writer(account));
        Auth::Accept
    }

    /// Whether a key without a site goes on for the word it came with: the word is good, or another line of the same device
    /// has used it up just now, and so brought the key in.
    fn worded(&mut self, user: &str, key: &PublicKey) -> bool {
        if user.parse::<Pass>().is_err() {
            return false;
        }
        self.pass(user).is_some_and(|pass| block_in_place(|| self.ssh.door.good(&pass))) || self.whose(key).is_some()
    }

    /// Whose key it is.
    fn whose(&mut self, key: &PublicKey) -> Option<Handle> {
        block_in_place(|| self.ssh.keys.find(key)).unwrap_or_else(|error| {
            tracing::error!(error = %Why::of(&error), "a key could not be looked up");
            self.who = Who::Lost;
            None
        })
    }

    /// The one-time word someone came with as their user name, if it is one and may be looked at: each counts as a try
    /// from there, as an invite does.
    fn pass(&mut self, user: &str) -> Option<Pass> {
        let pass: Pass = user.parse().ok()?;
        if self.tried.as_ref().is_none_or(|(tried, _)| *tried != pass) {
            let heard = self.ssh.door.hear(self.from).is_ok();
            // Said to them if no key of theirs gets in, whatever the word is.
            if !heard && let Who::Stranger(shown) = &mut self.who {
                shown.spent = true;
            }
            self.tried = Some((pass.clone(), heard));
        }
        self.tried.as_ref().filter(|(_, heard)| *heard).map(|_| pass)
    }

    /// Who has signed with this key and come with a good word; `None` when the word changes nothing.
    fn redeem(&mut self, user: &str, key: &PublicKey) -> Option<Who> {
        let pass = self.pass(user)?;
        match block_in_place(|| self.ssh.door.redeem(&pass, key)) {
            Ok((account, name)) => {
                tracing::info!(handle = %account.handle, %name, "a writer let in a computer");
                let who = Who::signed(&account);
                self.known.get_or_init(|| Known::Writer(account));
                Some(who)
            }
            Err(Shut::Out) => None,
            Err(shut) => {
                if let Shut::Broken(error) = &shut {
                    tracing::error!(error = %Why::of(error), "a computer could not be let in");
                }
                Some(Who::Turned(shut.to_string()))
            }
        }
    }
}
