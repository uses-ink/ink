mod build;
mod check;
mod completions;
mod explain;
mod import;
mod keep;
mod man;
mod new;
mod serve;
mod shipped;
mod source;
// All that only a server asks for, and needs unix for, is in here.
#[cfg(unix)]
mod work;

use std::ffi::OsString;
use std::net::IpAddr;
use std::process::ExitCode;

use camino::Utf8PathBuf;
use clap::builder::{NonEmptyStringValueParser, TypedValueParser};
use clap::error::ErrorKind;
use clap::{CommandFactory as _, Parser, Subcommand};

use crate::Failure;
use crate::error::Error;
pub use shipped::ship;
use source::Source;
#[cfg(unix)]
pub use work::Work;

/// A little website for your words: a folder of markdown becomes a site.
#[derive(Debug, Parser)]
#[command(name = "ink", bin_name = "ink", version, styles = show::HELP, after_help = Ink::EXITS)]
#[command(disable_help_subcommand = true, arg_required_else_help = true)]
pub struct Ink {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start a site: a folder with a first post and its settings.
    #[command(after_help = Ink::EXITS)]
    New(new::New),
    /// Build a folder into a site, to host yourself.
    #[command(after_help = Ink::EXITS)]
    Build(Box<build::Build>),
    /// Say what a build would do with each file, without writing a site.
    #[command(after_help = Ink::EXITS)]
    Check(Box<check::Check>),
    /// Preview a folder on this machine; open pages follow your changes.
    #[command(after_help = Ink::EXITS)]
    Serve(Box<serve::Serve>),
    /// Make a folder for ink out of a site of Hugo or Jekyll or a vault of Obsidian.
    #[command(after_help = Ink::EXITS)]
    Import(Box<import::Import>),
    /// Say what a code in a report means and what to do about it.
    #[command(after_help = Ink::EXITS)]
    Explain(explain::Explain),
    /// Print what completes ink's commands in a shell.
    #[command(hide = true, after_help = completions::Completions::INSTALL)]
    Completions(completions::Completions),
    /// Print the manual page, or write one for each command into a folder.
    #[command(hide = true, after_help = Ink::EXITS)]
    Man(man::Man),
    #[cfg(unix)]
    #[command(flatten)]
    Work(Work),
}

impl Ink {
    /// What [`model::Blame`] says through an exit code.
    const EXITS: &'static str = "Exit codes: 0 done, 1 the folder, 2 the command, 3 this machine, 4 a bug in ink.";

    /// Says what went wrong, if anything did, and whose move it is.
    #[must_use = "it says whose move it is"]
    pub fn end(done: exn::Result<(), Error>) -> ExitCode {
        let Err(failure) = done else { return ExitCode::SUCCESS };
        let failure = Failure::of(&failure);
        failure.print();
        ExitCode::from(failure.blame().exit())
    }

    /// The command that was typed.
    #[must_use]
    pub fn asked() -> Self {
        let words: Vec<OsString> = std::env::args_os().collect();
        // `--lan` takes its address after `=` alone, which clap does not say when one follows a space.
        let mut after = words.iter().skip_while(|word| *word != "--lan").skip(1);
        if let Some(address) = after.next().and_then(|word| word.to_str()?.parse::<IpAddr>().ok()) {
            let says = format!("write it as --lan={address}, with no space");
            Self::command().error(ErrorKind::InvalidValue, says).exit()
        }
        Self::parse_from(words)
    }

    /// Runs the command.
    ///
    /// # Errors
    /// What stopped it.
    pub fn run(self) -> exn::Result<(), Error> {
        match self.command {
            Command::New(command) => command.run(),
            Command::Build(command) => command.run(),
            Command::Check(command) => command.run(),
            Command::Serve(command) => command.run(),
            Command::Import(command) => command.run(),
            Command::Explain(command) => command.run(),
            Command::Completions(command) => command.run(),
            Command::Man(command) => command.run(),
            #[cfg(unix)]
            Command::Work(work) => work.run(),
        }
    }
}

/// A folder as an argument names it: an empty name is none, and is a mistake in the command.
fn folder() -> impl TypedValueParser<Value = Utf8PathBuf> {
    NonEmptyStringValueParser::new().map(Utf8PathBuf::from)
}
