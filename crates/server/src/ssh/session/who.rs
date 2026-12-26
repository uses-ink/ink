use russh::keys::{Algorithm, PublicKey};

use crate::crowd::{Place, Seat};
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
    Late,
    /// Someone whose account could not be read.
    Lost,
}

impl Who {
    /// Someone who has signed with the key of this account.
    pub fn signed(account: &Account) -> Self {
        tracing::debug!(handle = %account.handle, key = %Keys::print(&account.key), "signed in");
        Self::Writer(account.clone())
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
    Guest(PublicKey, #[expect(dead_code, reason = "held as long as the connection is")] Seat),
}
