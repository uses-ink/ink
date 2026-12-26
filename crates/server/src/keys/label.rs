use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use model::{Handle, HandleError};
use russh::keys::ssh_key::Fingerprint;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

/// What a writer calls one of their computers: a word as short and plain as a handle, for it is typed as one is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Name(Handle);

/// How a writer says which of their keys they mean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Which {
    /// By the name of its computer.
    Name(Name),
    /// As `ssh-keygen -l` shows it: `SHA256:…`
    Print(Fingerprint),
}

/// What is known of the computer a key is on. It is no part of the account: writing it down never brings back a key that
/// is taken off meanwhile.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Label {
    /// Its name, which no other computer of the writer has.
    #[serde_as(as = "DisplayFromStr")]
    pub name: Name,
    /// When it was last here, to the hour; none when it never was.
    pub used: Option<Timestamp>,
}

impl Name {
    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// One for a computer nobody has named, unlike all of those.
    pub(crate) fn unlike(taken: &[&Self]) -> Result<Self, HandleError> {
        let mut number = 1_usize;
        loop {
            let name: Self = format!("computer-{number}").parse()?;
            if !taken.contains(&&name) {
                return Ok(name);
            }
            number += 1;
        }
    }
}

impl FromStr for Name {
    type Err = HandleError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl FromStr for Which {
    type Err = HandleError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // No name has the colon of a fingerprint.
        text.parse().map(Self::Print).or_else(|_| text.parse().map(Self::Name))
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::Name;

    #[test]
    fn a_computer_nobody_named_gets_the_first_number_that_is_free() {
        let name = |text: &str| text.parse::<Name>().unwrap();
        assert_eq!(Name::unlike(&[]).unwrap(), name("computer-1"));
        let taken = [name("laptop"), name("computer-1"), name("computer-3")];
        assert_eq!(Name::unlike(&taken.iter().collect::<Vec<_>>()).unwrap(), name("computer-2"));
    }
}
