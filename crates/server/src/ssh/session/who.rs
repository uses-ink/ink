use russh::keys::{Algorithm, PublicKey};

use super::Session;
use crate::crowd::{Place, Seat, Taken};
use crate::keys::{Account, Keys};

/// Who is on the other side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    /// Someone with an account, and the key they came with.
    Writer(Account),
    /// Someone without, and what they showed.
    Stranger(Shown),
    /// Someone without, who has proven that this key is theirs, and where they come from.
    Guest(PublicKey, Place),
    /// Someone without a site whose word is good and who does not get in all the same, told why.
    Turned(String),
    /// Someone who wants to sign up when too many do.
    Late(Taken),
    /// Someone whose account could not be read.
    Lost,
}

impl Who {
    /// Someone who has signed with the key of this account.
    pub fn signed(account: &Account) -> Self {
        tracing::debug!(handle = %account.handle, key = %Keys::print(&account.key), "signed in");
        Self::Writer(account.clone())
    }

    /// What is said to one who wants to sign up when there is no seat for it.
    pub const fn late(taken: Taken) -> &'static str {
        match taken {
            Taken::All => "too many are signing up right now: try again in a few minutes",
            Taken::Theirs => "too many sign-ups from your address are open: close one, or try again in a few minutes",
        }
    }
}

/// What a stranger showed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    /// Their keys, as `ssh-keygen -l` writes them.
    pub keys: Vec<String>,
    /// Whether their client signs with SHA-1.
    pub old: bool,
    /// Whether they came with a one-time word from an address that has tried too often.
    pub spent: bool,
}

impl Shown {
    /// Whether others can forge what is signed in this way: RSA with SHA-1.
    pub const fn forged(algorithm: &Algorithm) -> bool {
        matches!(algorithm, Algorithm::Rsa { hash: None })
    }
}

/// What is known of who came in.
#[derive(Debug)]
pub enum Known {
    /// Their account.
    Writer(Account),
    /// That they have a key and no account, and their place among those signing up.
    Guest(PublicKey, Seat),
}

impl Session {
    /// Someone without an account who has proven that this key is theirs, and wants to sign up. When too many do they are
    /// told so once inside, and are gone after the greeting as any stranger.
    pub(super) fn guest(&self, key: &PublicKey) -> Who {
        match self.ssh.guests.seat(self.seat.from(), self.seat.end().clone()) {
            Ok(seat) => {
                self.seat.stay();
                self.known.get_or_init(|| Known::Guest(key.clone(), seat));
                Who::Guest(key.clone(), self.seat.from())
            }
            Err(taken) => Who::Late(taken),
        }
    }
}
