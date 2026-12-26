#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::num::{IntErrorKind, ParseIntError};

use anstream::ColorChoice;
use camino::{Utf8Path, Utf8PathBuf};
use clap::builder::{Resettable, Str};
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, ArgMatches, Command, Id};
use ink_server::Mistake;
use model::{Either, Near};

use super::config::Config;

/// The command line, where each setting has the flag and the variable its key makes.
///
/// An argument written without a flag of its own, on the whole program or on one of the commands in `inner`, is a
/// setting: its id is its key. The first of them has every one; the others take some of the same.
#[derive(Clone)]
pub struct Line {
    command: Command,
    inner: &'static [&'static str],
    keys: Vec<Id>,
    /// The file of settings read when none is named, if it is there.
    usual: Utf8PathBuf,
}

/// What is at a path of a file of settings.
pub enum Place<'a> {
    Setting(&'a Arg),
    /// Settings, one word further.
    Section,
    /// Nothing, but perhaps this was meant.
    Nothing(Near),
}

impl Line {
    /// What the variable of every setting begins with.
    const PREFIX: &str = "INK";
    /// The flag after which nothing is said in colour.
    pub const PLAIN: &str = "plain";
    /// The command that writes the file of settings.
    pub const WRITES: &str = "init";
    /// What stands between the words of a key.
    pub const DOT: &str = ".";

    pub fn new(command: Command, inner: &'static [&'static str]) -> Self {
        let mut line = Self { command, inner, keys: Vec::new(), usual: Config::USUAL.into() };
        line.keys = line.args().filter(|arg| arg.get_long().is_none()).map(|arg| arg.get_id().clone()).collect();
        let order = line.keys.clone();
        let line = line.each(|arg| {
            let place = order.iter().position(|id| id == arg.get_id()).unwrap_or(order.len());
            let key = arg.get_id().to_string();
            let arg = if arg.get_env().is_none() { arg.env(Self::variable(&key)) } else { arg };
            arg.long(key).hide_env(true).display_order(place + 1)
        });
        // The first says what each setting is for; the help of the others is about what they do.
        line.others(|arg| arg.hide(true))
    }

    /// The same, with every setting of the commands after the first changed.
    fn others(self, change: impl Fn(Arg) -> Arg) -> Self {
        let Self { mut command, inner, keys, usual } = self;
        let change = |arg: Arg| if keys.contains(arg.get_id()) { change(arg) } else { arg };
        for name in inner.iter().skip(1) {
            command = command.mut_subcommand(name, |command| command.mut_args(&change));
        }
        Self { command, inner, keys, usual }
    }

    /// Every setting, in the order it is told of.
    pub fn settings(&self) -> impl Iterator<Item = &Arg> {
        self.args().filter(|arg| self.keys.contains(arg.get_id()))
    }

    /// The variable that sets the setting with this key.
    fn variable(key: &str) -> String {
        [Self::PREFIX].into_iter().chain(key.split(Self::DOT)).collect::<Vec<_>>().join("_").to_uppercase()
    }

    /// Reads a flag over a variable, that over the file, and that over what a setting is by itself.
    ///
    /// # Errors
    /// When a variable or the file sets what is no setting, or to what it cannot be. What is wrong with the command
    /// line, and help, end the program here.
    pub fn read(
        self,
        words: &[OsString],
        variables: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> exn::Result<ArgMatches, Mistake> {
        // Which file it is has to be known before what is in it.
        let ahead = self.clone().each(|arg| arg.required(false).env(Resettable::Reset));
        let Ok(ahead) = ahead.command.try_get_matches_from(words) else {
            return Ok(self.command.get_matches_from(words));
        };
        // Before anything is said, of the file too.
        if ahead.get_flag(Self::PLAIN) {
            ColorChoice::Never.write_global();
        }
        // The one that writes the file does not read it first.
        if ahead.subcommand_name() == Some(Self::WRITES) {
            return Ok(self.command.get_matches_from(words));
        }
        self.heard(variables)?;
        let named = ahead.get_one::<Utf8PathBuf>(Config::ID).cloned();
        let line = match named.or_else(|| self.there(ahead.subcommand_name())) {
            Some(path) => {
                let file = Config::open(&path)?;
                let given = file.values(&self)?;
                let line = given.into_iter().fold(self, |line, (id, value)| line.with(&id, &value));
                line.named(&path)
            }
            None => self,
        };
        Ok(line.command.get_matches_from(words))
    }

    /// The usual file, for a command a host types: every one of those goes by the folder, which is a setting. One that
    /// is hidden is the server's own, told all on its command line. A file that may be there and cannot be looked at is
    /// given too, so that reading it says why.
    fn there(&self, command: Option<&str>) -> Option<Utf8PathBuf> {
        let typed = !self.command.find_subcommand(command?)?.is_hide_set();
        (typed && !matches!(self.usual.try_exists(), Ok(false))).then(|| self.usual.clone())
    }

    /// The same, where the command is told which file it was.
    fn named(self, path: &Utf8Path) -> Self {
        let Self { command, inner, keys, usual } = self;
        let command = command.mut_arg(Config::ID, |arg| arg.default_value(path.to_string()));
        Self { command, inner, keys, usual }
    }

    /// What is at a path of words.
    pub fn at(&self, path: &[&str]) -> Place<'_> {
        if let Some(id) = self.keys.iter().find(|id| id.as_str().split(Self::DOT).eq(path.iter().copied())) {
            let setting = self.args().find(|arg| arg.get_id() == id).map(Place::Setting);
            return setting.unwrap_or(Place::Section);
        }
        if self.under(path).next().is_some() {
            return Place::Section;
        }
        let near = path.split_last().map(|(typed, above)| Near::of(typed, self.under(above)));
        Place::Nothing(near.unwrap_or_default())
    }

    /// Whether a setting can be this; if not, why.
    pub fn takes(setting: &Arg, value: &OsStr) -> Result<(), String> {
        let alone = setting.clone().long(Resettable::<Str>::Reset).env(Resettable::Reset).global(false);
        let command = Command::new(Self::PREFIX).no_binary_name(true).arg(alone);
        command.try_get_matches_from([OsStr::new("--"), value]).map(drop).map_err(|error| Self::why(&error))
    }

    /// The words that come right after this path in some key.
    fn under<'a>(&'a self, path: &'a [&'a str]) -> impl Iterator<Item = &'a str> {
        self.keys.iter().filter_map(|id| {
            let mut words = id.as_str().split(Self::DOT);
            path.iter().all(|word| words.next() == Some(word)).then(|| words.next()).flatten()
        })
    }

    /// Looks at every variable that is ours by its name.
    fn heard(&self, variables: impl IntoIterator<Item = (OsString, OsString)>) -> exn::Result<(), Mistake> {
        let ours = |name: &str| name.split_once('_').is_some_and(|(first, _)| first.eq_ignore_ascii_case(Self::PREFIX));
        for (name, value) in variables {
            let name = name.to_string_lossy();
            if !ours(&name) {
                continue;
            }
            let Some(arg) = self.args().find(|arg| arg.get_env() == Some(OsStr::new(&*name))) else {
                let known = self.args().filter_map(|arg| arg.get_env()?.to_str()).filter(|name| ours(name));
                exn::bail!(Mistake::Variable { near: Near::of(&name, known), name: name.into_owned() });
            };
            if self.keys.contains(arg.get_id())
                && let Err(says) = Self::takes(arg, &value)
            {
                exn::bail!(Mistake::Given { name: name.into_owned(), says });
            }
        }
        Ok(())
    }

    /// The same, where this is what the setting is unless it is said.
    fn with(self, id: &Id, value: &str) -> Self {
        self.each(|arg| if arg.get_id() == id { arg.required(false).default_value(value.to_owned()) } else { arg })
    }

    /// The same, with every setting changed.
    fn each(self, change: impl Fn(Arg) -> Arg) -> Self {
        let Self { command, inner, keys, usual } = self;
        let change = |arg: Arg| if keys.contains(arg.get_id()) { change(arg) } else { arg };
        let command = inner.iter().fold(command.mut_args(&change), |command, name| {
            command.mut_subcommand(name, |command| command.mut_args(&change))
        });
        Self { command, inner, keys, usual }
    }

    fn args(&self) -> impl Iterator<Item = &Arg> {
        let inner = self.inner.first().and_then(|name| self.command.find_subcommand(name));
        self.command.get_arguments().chain(inner.into_iter().flat_map(Command::get_arguments))
    }

    /// Why clap does not take a value, without the flag it would name.
    fn why(error: &clap::Error) -> String {
        if let Some(cause) = std::error::Error::source(error) {
            return match cause.downcast_ref::<ParseIntError>().map(ParseIntError::kind) {
                Some(IntErrorKind::Zero) => "none at all is not enough".to_owned(),
                Some(IntErrorKind::PosOverflow) => "that is more than there can be".to_owned(),
                Some(_) => "a whole number goes here".to_owned(),
                None => cause.to_string(),
            };
        }
        match error.get(ContextKind::ValidValue) {
            Some(ContextValue::Strings(names)) if !names.is_empty() => format!("it is {}", Either(names)),
            _ if error.kind() == ErrorKind::InvalidValue => "something goes here".to_owned(),
            _ => error.kind().to_string(),
        }
    }
}
