use std::num::NonZeroUsize;

use model::{Guess, Near, Place};
use strum::{EnumMessage as _, VariantArray as _};

use super::{Ask, Denied, Numbers, Want, Wish};

/// A word that asks for something: a noun shows something, a verb does something. The last name of each is the one ink calls it by; the others are what someone may
/// try first.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, strum::EnumString, strum::Display, strum::EnumMessage, strum::VariantArray,
)]
pub enum Verb {
    #[strum(serialize = "?", serialize = "-h", serialize = "--help", to_string = "help")]
    Help,
    #[strum(serialize = "check", serialize = "report", serialize = "warnings", to_string = "status")]
    Status,
    #[strum(serialize = "reads", serialize = "views", serialize = "visitors", to_string = "stats")]
    Stats,
    #[strum(serialize = "dir", serialize = "list", to_string = "ls")]
    List,
    #[strum(serialize = "search", serialize = "grep", to_string = "find")]
    Find,
    #[strum(serialize = "show", to_string = "cat")]
    Read,
    #[strum(serialize = "del", serialize = "delete", serialize = "remove", to_string = "rm")]
    Remove,
    #[strum(serialize = "move", serialize = "rename", to_string = "mv")]
    Move,
    #[strum(serialize = "revert", serialize = "restore", to_string = "undo")]
    Undo,
    #[strum(serialize = "log", serialize = "versions", serialize = "changes", to_string = "history")]
    History,
    #[strum(serialize = "invite", to_string = "invites")]
    Invites,
    #[strum(serialize = "key", to_string = "keys")]
    Keys,
    #[strum(serialize = "look", serialize = "theme", serialize = "config", to_string = "settings")]
    Settings,
    #[strum(to_string = "leave")]
    Leave,
    #[strum(serialize = "domains", to_string = "domain")]
    Domain,
}

impl Verb {
    /// The flags people type by habit, which change nothing here: `rm` takes folders as it is.
    const HABITS: &'static str = "1aAdfFhilrRtv";

    /// Reads what comes after it.
    pub fn ask(self, rest: &str) -> Ask {
        // `-h` is a habit of `ls` and its like, where it means another thing.
        if rest == "--help" || (rest == "-h" && !matches!(self, Self::List | Self::Remove | Self::Move)) {
            return Ask::Help(Some(self).filter(|verb| *verb != Self::Help));
        }
        let asked = match self {
            // A word that is none is answered with all of them.
            Self::Help => return Ask::Help(rest.parse().ok().filter(|verb| *verb != Self::Help)),
            Self::Status => self.alone(rest, Ask::Status),
            Self::Stats => Numbers::read(rest).map(Ask::Stats),
            Self::Undo if rest.is_empty() => Ok(Ask::Undo(NonZeroUsize::MIN)),
            Self::Undo => rest.parse().map(Ask::Undo).map_err(|_| Denied::Steps),
            Self::History => self.alone(rest, Ask::History),
            Self::Invites => self.alone(rest, Ask::Invites),
            Self::Settings => self.alone(rest, Ask::Settings),
            Self::List => Self::flags(rest).and_then(|(flags, name)| {
                let place = if name.is_empty() { Place::Root } else { Place::typed(name)? };
                Ok(Ask::List { place, long: flags.contains('l') })
            }),
            // A flag it does not know may be what is looked for.
            Self::Find => match Self::flags(rest).map_or(rest, |(_, words)| words) {
                "" => Err(Denied::Nothing),
                words => Ok(Ask::Find(words.to_owned())),
            },
            Self::Read => self.named(rest).and_then(|name| Ask::file(name, Ask::Read)),
            Self::Remove => Self::flags(rest).and_then(|(_, name)| match Place::typed(self.named(name)?)? {
                Place::At(path) => Ok(Ask::Remove(path)),
                Place::Root => Err(Denied::Whole),
            }),
            Self::Move => Self::pair(rest),
            Self::Keys => Wish::read(rest).map(Ask::Key),
            Self::Domain => Want::read(rest).map(Ask::Domain),
            Self::Leave if rest.is_empty() => Ok(Ask::Leave(None)),
            Self::Leave => rest.parse().map(|who| Ask::Leave(Some(who))).map_err(|_| Denied::Leave),
        };
        asked.unwrap_or_else(Ask::No)
    }

    /// The one someone meant who typed this, whichever of its names that is near to.
    pub fn meant(typed: &str) -> Guess {
        let names =
            Self::VARIANTS.iter().flat_map(|verb| verb.get_serializations().iter().map(move |name| (verb, name)));
        let near = names.filter_map(|(verb, name)| Some((Near::far(typed, name)?, verb.to_string())));
        Guess { written: typed.to_owned(), near: Near::nearest(near) }
    }

    fn alone(self, rest: &str, ask: Ask) -> Result<Ask, Denied> {
        if rest.is_empty() { Ok(ask) } else { Err(Denied::More(self)) }
    }

    fn named(self, rest: &str) -> Result<&str, Denied> {
        match rest {
            "" => Err(Denied::Nameless(self)),
            _ if rest.starts_with('-') => Err(Denied::Flag),
            name => Ok(name),
        }
    }

    /// Two names, which unlike one need quotes when they have spaces.
    fn pair(rest: &str) -> Result<Ask, Denied> {
        let (_, rest) = Self::flags(rest)?;
        let words = shlex::split(rest).ok_or(Denied::Quote)?;
        let [from, to] = words.as_slice() else { return Err(Denied::Pair) };
        let Place::At(from) = Place::typed(from)? else { return Err(Denied::Whole) };
        Ok(Ask::Move { from, to: Place::typed(to)?, inside: to.ends_with('/') })
    }

    /// The flags before a name, and the name: the rest is one, so one with spaces needs no quotes.
    fn flags(rest: &str) -> Result<(&str, &str), Denied> {
        let mut name = rest;
        while let Some(flag) = name.strip_prefix('-') {
            let (flag, after) = flag.split_once(char::is_whitespace).unwrap_or((flag, ""));
            if flag.is_empty() || !flag.chars().all(|c| Self::HABITS.contains(c)) {
                return Err(Denied::Flag);
            }
            name = after.trim_start();
        }
        Ok((rest.strip_suffix(name).unwrap_or_default(), name))
    }
}
