mod numbers;
#[cfg(test)]
mod tests;
mod verb;
mod want;
mod wish;

use std::num::NonZeroUsize;

use model::{Guess, Handle, Path, Place};
use site::Class;
use strum::IntoStaticStr;

use super::denied::Denied;
use super::scp::Scp;
pub use numbers::{Form, Numbers, Of, Part};
pub use verb::Verb;
pub use want::{Change, Want};
pub use wish::{Act, Wish};

/// What someone asks of the server on one channel.
#[derive(Debug, Clone, PartialEq, Eq, IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum Ask {
    /// `ssh uses.ink`: all there is, to move around in; [`Self::Status`] where no terminal shows it.
    Visit,
    /// `ssh uses.ink status`: how the site stands, and all there is to say of it.
    Status,
    /// `ssh uses.ink stats hi.md 90d`: how often its pages are read.
    Stats(Numbers),
    /// `ssh uses.ink help`: what can be asked; with a word, or as `mv --help`, what that one takes.
    Help(Option<Verb>),
    /// `ssh uses.ink ls notes`: what is in the folder, or in one inside it.
    List {
        /// Where.
        place: Place,
        /// Whether the size of each file is asked for.
        long: bool,
    },
    /// `ssh uses.ink find bracket oil`: which files have these words.
    Find(String),
    /// `ssh uses.ink cat hi.md`: what is in a file.
    Read(Path),
    /// `ssh uses.ink rm hi.md`: delete a file, or a folder with all in it.
    Remove(Path),
    /// `ssh uses.ink mv hi.md hello.md`: give a file or a folder another name.
    Move {
        /// What.
        from: Path,
        /// To where.
        to: Place,
        /// Whether that is said to be a folder, for it to go in.
        inside: bool,
    },
    /// `ssh uses.ink undo 2`: the folder as it was before its last changes, one when no number is given.
    Undo(NonZeroUsize),
    /// `ssh uses.ink history`: the changes that can be undone.
    History,
    /// `ssh uses.ink invites`: those the writer has to give.
    Invites,
    /// `ssh uses.ink settings`: where the look and the other settings are written.
    Settings,
    /// `ssh uses.ink notes/hi.md`: take what comes in as that file.
    Pipe(Path),
    /// `sftp uses.ink`, and what scp and sshfs run: the folder itself.
    Sftp,
    /// What an old scp runs: take the files it sends, or send it some.
    Scp(Scp),
    /// What rsync runs here with these words: take what it sends.
    Rsync(Vec<String>),
    /// What git runs here: take a push.
    Push,
    /// `ssh uses.ink keys`: something about the writer's own keys.
    Key(Wish),
    /// `ssh uses.ink domain`: a domain of the writer's own.
    Domain(Want),
    /// `ssh uses.ink leave`: what leaving means, and with their own name after it, to do so.
    Leave(Option<Handle>),
    /// Something that is not done.
    No(Denied),
}

impl Ask {
    /// Reads the command of `ssh uses.ink <command>`. A lone word with a dot or a slash in it is a file, and so is all
    /// that starts with a slash; the rest is a command, so that one ink does not know is never published.
    pub fn read(command: &[u8]) -> Self {
        let Ok(text) = std::str::from_utf8(command) else { return Self::No(Denied::Text) };
        let text = text.trim();
        let (first, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        let rest = rest.trim_start();
        if let Ok(verb) = first.parse::<Verb>() {
            return verb.ask(rest);
        }
        let file = |name| Self::file(name, Self::Pipe);
        let asked = match (first, rest) {
            ("", _) => Ok(Self::Status),
            // It quotes the path for a shell, which is not there.
            ("scp" | "rsync" | "git-receive-pack", words) if !words.is_empty() => match (first, shlex::split(words)) {
                (_, None) => Err(Denied::Quote),
                ("rsync", Some(words)) => Ok(Self::Rsync(words)),
                ("git-receive-pack", Some(words)) => Self::push(&words),
                (_, Some(words)) => Scp::read(&words).map(Self::Scp),
            },
            ("git-upload-pack" | "git-upload-archive", place) if !place.is_empty() => Err(Denied::Fetch),
            ("git-lfs-authenticate" | "git-lfs-transfer", place) if !place.is_empty() => Err(Denied::Lfs),
            // A flag comes after a program: `/bin/sh -c ...`, as Ansible would run its own things here.
            (program, words) if program.starts_with('/') && Self::flagged(words) && !Self::markdown(words) => {
                Err(Denied::Program)
            }
            _ if text.starts_with('/') => file(text),
            (name, "") if name.contains(['.', '/']) => file(name),
            // Only the last word can end a file's name.
            _ if rest.contains('.') => Err(Denied::Spaced(Verb::meant(first), text.to_owned())),
            _ => Err(match Verb::meant(first) {
                Guess { near, written } if rest.is_empty() && near.name().is_none() => Denied::Bare(written),
                guess => Denied::Unknown(guess),
            }),
        };
        asked.unwrap_or_else(Self::No)
    }

    /// Whether someone typed it to read the answer, and no program of theirs shows it among lines of its own.
    pub fn typed(&self) -> bool {
        match self {
            Self::Pipe(_) | Self::Sftp | Self::Scp(_) | Self::Rsync(_) | Self::Push => false,
            Self::No(why) => why.typed(),
            _ => true,
        }
    }

    /// Whether these words begin with a flag, `-c` or `--version`, which `/notes - first.md` has none of.
    fn flagged(words: &str) -> bool {
        words.starts_with('-') && words.trim_start_matches('-').starts_with(char::is_alphabetic)
    }

    /// Whether these words end the name of a text, as in `/notes -v2.md`. Only of those: a program may well be told to
    /// read a file of another kind.
    fn markdown(words: &str) -> bool {
        words
            .parse::<Path>()
            .is_ok_and(|path| path.extension().is_some_and(|extension| Class::MARKDOWN.contains(&extension.as_str())))
    }

    /// What is asked of a file, which a name with a slash behind it is not.
    fn file(name: &str, ask: impl FnOnce(Path) -> Self) -> Result<Self, Denied> {
        match Place::typed(name)? {
            Place::At(path) if !name.ends_with('/') => Ok(ask(path)),
            _ => Err(Denied::Folder),
        }
    }

    /// There is one repository, whatever it is called, but a folder in the address asks for something else.
    fn push(words: &[String]) -> Result<Self, Denied> {
        match words {
            [place] if Place::shell(place).is_ok_and(|place| place == Place::Root) => Ok(Self::Push),
            _ => Err(Denied::Repo),
        }
    }
}
