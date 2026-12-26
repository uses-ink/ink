mod check;
mod config;
mod domains;
mod furnish;
mod health;
mod init;
mod invites;
mod keys;
mod log;
mod noted;
mod owner;
mod rate;
mod run;
mod setting;
mod space;
mod status;
mod time;
mod writers;

use std::ffi::OsString;
use std::fmt::Arguments;
use std::io::{ErrorKind, IsTerminal as _, Write as _};
use std::os::unix::fs::MetadataExt as _;
use std::process::ExitCode;

use camino::Utf8PathBuf;
use clap::builder::{NonEmptyStringValueParser, TypedValueParser};
use clap::{Args, CommandFactory as _, FromArgMatches as _, Parser, Subcommand};
use cli::{Ink, Work};
use config::Config;
use exn::{Exn, ResultExt};
use ink_server::{Error, Layout, Mistake};
pub use log::graded;
use model::Handle;
use owner::Owner;
use setting::Line;
use show::{Columns, Screen};

use crate::Failure;

/// ink for many writers: folders come in over ssh, sites go out over http.
///
/// Each setting has one key: `ssh.idle` is `--ssh.idle=5m`, `INK_SSH_IDLE=5m`, or `idle = "5m"` under `[ssh]` in the file
/// that `--config` names. A flag wins over a variable, and that over the file.
#[derive(Debug, Parser)]
#[command(name = "ink-server", version, styles = show::HELP)]
#[command(disable_help_subcommand = true, arg_required_else_help = true)]
pub struct Server {
    #[command(subcommand)]
    command: Command,
    /// The TOML file with the settings [default: /etc/ink/ink.toml, when it is there].
    #[arg(id = Config::ID, long, global = true, value_name = "FILE", env = "INK_CONFIG", display_order = 0, value_parser = Root::path())]
    config: Option<Utf8PathBuf>,
    /// Says everything without colour, as `NO_COLOR=1` does.
    #[arg(id = Line::PLAIN, long = "no-color", global = true, display_order = 900)]
    plain: bool,
    #[command(flatten)]
    root: Root,
    #[command(flatten)]
    log: log::Log,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Takes folders over ssh and serves their sites until it is told to stop.
    Run(Box<run::Run>),
    /// Writes a file of settings with every one in it, if there is none: the file `--config` names, or `ink.toml`.
    Init(init::Init),
    /// Says what is wrong with this server, before it matters. It takes the settings `run` takes.
    Check(Box<check::Check>),
    /// Says what the server holds: writers, room, builds, and the last backup.
    Status(Box<status::Status>),
    /// Asks the server on this machine whether it answers.
    Health(health::Health),
    /// Lists the ssh keys that may publish, and as whom; adds one, or removes one.
    Keys {
        #[command(subcommand)]
        change: Option<keys::Change>,
    },
    /// Lists the invites nobody has used, each of which lets one person sign up; makes and takes back.
    Invites {
        #[command(subcommand)]
        change: Option<invites::Change>,
    },
    /// Lists writers; closes one, lets one back in, gives one another room, writes one out, or deletes one.
    Writers {
        #[command(subcommand)]
        change: Option<writers::Change>,
    },
    /// Lists writers' own domains; takes one back, or blocks one.
    Domains {
        #[command(subcommand)]
        change: Option<domains::Change>,
    },
    /// Builds ink's own site; the server asks for it when it starts.
    #[command(hide = true)]
    Furnish(furnish::Furnish),
    #[command(flatten)]
    Work(Work),
}

impl Command {
    fn say(text: Arguments<'_>) -> exn::Result<(), Error> {
        let mut out = std::io::stdout().lock();
        write!(out, "{text}").and_then(|()| out.flush()).or_raise(|| Error::Reply)
    }
}

impl Command {
    /// Says rows on stdout, or beside it that there are none.
    fn list<const N: usize>(rows: &Columns<N>, none: &str) -> exn::Result<(), Error> {
        if rows.0.is_empty() {
            Screen::print(&format!("{none}\n"));
            return Ok(());
        }
        Self::say(format_args!("{}", rows.draw(&Screen::stdout())))
    }

    /// Says rows, then what could not be read, which makes the command fail.
    fn all<const N: usize>(rows: &Columns<N>, mut bad: Vec<Exn<Error>>, none: &str) -> exn::Result<(), Error> {
        let Some(last) = bad.pop() else { return Self::list(rows, none) };
        if !rows.0.is_empty() {
            Self::list(rows, none)?;
        }
        for error in &bad {
            Failure::of(error).print();
        }
        Err(last)
    }

    /// Who let someone in, or may.
    fn giver(from: Option<&Handle>) -> String {
        from.map_or_else(|| "from the host".to_owned(), |from| format!("from {from}"))
    }
}

/// Where everything is.
#[derive(Debug, Args)]
#[group(skip)]
struct Root {
    /// The folder the server keeps everything in.
    #[arg(id = "root", global = true, value_name = "FOLDER", default_value = Root::USUAL, value_parser = Root::path())]
    root: Utf8PathBuf,
}

impl Server {
    /// What the command line, the variables and the file of settings ask for. What is wrong with the command line, and
    /// help, end the program here.
    ///
    /// # Errors
    /// When a variable or the file is wrong.
    pub fn read(
        words: &[OsString],
        variables: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> exn::Result<Self, Mistake> {
        let matches = Self::line().read(words, variables)?;
        let server = Self::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
        if let Command::Writers { change: Some(change) } = &server.command {
            change.fits(std::io::stdout().is_terminal())?;
        }
        Ok(server)
    }

    fn line() -> Line {
        Line::new(Self::command(), &["run", "check", "status", "health"])
    }

    /// Runs the command.
    ///
    /// # Errors
    /// What stopped it.
    pub fn run(self) -> exn::Result<ExitCode, Error> {
        // What does the server's work says what went wrong to it, and keeps no log.
        if !matches!(self.command, Command::Work(_) | Command::Check(_)) {
            self.log.start();
        }
        match self.command {
            Command::Check(command) => return command.run(&self.root, self.config.as_deref()),
            Command::Run(command) => command.run(&self.root),
            Command::Init(command) => command.run(&self.root, self.config),
            Command::Status(command) => command.run(&self.root),
            Command::Health(command) => command.run(),
            Command::Keys { change } => keys::Change::run(change, &self.root),
            Command::Invites { change } => invites::Change::run(change, &self.root),
            Command::Writers { change } => writers::Change::run(change, &self.root),
            Command::Domains { change } => domains::Change::run(change, &self.root),
            Command::Furnish(command) => command.run(&self.root),
            Command::Work(work) => return Ok(Ink::end(work.run())),
        }?;
        Ok(ExitCode::SUCCESS)
    }
}

impl Root {
    /// Where the server keeps everything unless it is told.
    const USUAL: &str = "/var/lib/ink";

    /// Reads a path that is not empty.
    fn path() -> impl TypedValueParser<Value = Utf8PathBuf> {
        NonEmptyStringValueParser::new().map(Utf8PathBuf::from)
    }

    /// It, for the server, which makes it when it is missing.
    fn layout(&self) -> Layout {
        Layout::new(&self.root)
    }

    /// It, for all other commands: in a mistyped one nobody is, and what was put there no server would see. Nor could it
    /// read what another user than its own puts in the right one, so root becomes the one whose folder it is.
    fn there(&self) -> exn::Result<Layout, Error> {
        let path = || self.root.clone();
        let folder = match std::fs::metadata(&self.root) {
            Err(error) if error.kind() == ErrorKind::NotFound => exn::bail!(Error::Nowhere { path: path() }),
            folder => folder.or_raise(|| Error::Keep { path: path() })?,
        };
        Owner::of(&folder).become_from_root(&self.root)?;
        if folder.uid() != rustix::process::geteuid().as_raw() {
            exn::bail!(Error::Foreign { path: path() });
        }
        self.layout().settled()
    }
}
