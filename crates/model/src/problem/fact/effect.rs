use std::fmt;

use crate::{Account, Mail, Me};

/// What an entry of `me` does.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect {
    /// Readers reply to this address, which they see when they do.
    Reply(Mail),
    /// A search by this name finds the account.
    Find(String, Account),
    /// Nothing: another of its kind, this one, came before it.
    Nothing(Me),
}

impl fmt::Display for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reply(mail) => {
                write!(f, "readers can now reply by mail, to {mail}. they see that address when they do")
            }
            Self::Find(asked, found) => write!(f, "on mastodon and the like, a search for {asked} now finds {found}"),
            Self::Nothing(Me::Account(first)) => {
                write!(f, "a search finds the first account in me, {first}. this one does nothing")
            }
            Self::Nothing(first) => {
                write!(f, "readers write to the first mail address in me, {first}. this one does nothing")
            }
        }
    }
}
