use super::Lines;
use super::Word::{Art, Enter, Given, Plain};
use super::shown::Shown;

impl Shown<'_> {
    /// How a key is made: what `ssh-keygen` says, without the places it keeps things at. The picture is of a key that
    /// was thrown away.
    pub fn key() -> Lines {
        const PICTURE: [&str; 11] = [
            "+--[ED25519 256]--+",
            "|  =O=..          |",
            "| o ++. .         |",
            "|+.o . . o .      |",
            "|+o o   = . .     |",
            "|.o .... S .      |",
            "|o+ .o.+o =       |",
            "|o + EB..+        |",
            "| o.+=o.          |",
            "|.+=o=o           |",
            "+----[SHA256]-----+",
        ];
        let said = [
            Self::typed("ssh-keygen -t ed25519"),
            Self::line(&[(Plain, "Generating public/private ed25519 key pair.")]),
            Self::line(&[(Plain, "Enter file in which to save the key: "), (Enter, "")]),
            Self::line(&[(Plain, "Enter passphrase (empty for no passphrase): "), (Enter, "")]),
            Self::line(&[(Plain, "Enter same passphrase again: "), (Enter, "")]),
            Self::line(&[(Plain, "The key's randomart image is:")]),
        ];
        said.into_iter().chain(PICTURE.map(|line| Self::line(&[(Art, line)]))).collect()
    }

    /// How signing up goes, in short.
    pub fn join(self) -> Lines {
        let typed = [
            Self::typed(self.here.gate.join()),
            vec![(Plain, format!("ED25519 key fingerprint is {}.", self.here.print).into())],
            Self::line(&[(Plain, "Are you sure you want to continue connecting (yes/no)? "), (Given, "yes")]),
            vec![],
        ];
        [&typed[..], &self.greeting(), &[vec![]], &self.answers(), &self.done()].concat()
    }
}
