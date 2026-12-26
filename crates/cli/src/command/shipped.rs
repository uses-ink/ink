//! What a writer is shipped of the command line: the commands that are theirs, without those a server runs.

use clap::{Command, CommandFactory as _};

use super::Ink;

/// The commands as completions and manual pages know them.
pub fn commands() -> Command {
    let all = Ink::command();
    let shown: Vec<Command> = all.get_subcommands().filter(|command| !command.is_hide_set()).cloned().collect();
    let mut public = Command::new("ink").version(env!("CARGO_PKG_VERSION")).disable_help_subcommand(true);
    public = public.args(all.get_arguments().cloned()).subcommands(shown);
    if let Some(about) = all.get_about() {
        public = public.about(about.clone());
    }
    if let Some(after) = all.get_after_help() {
        public = public.after_help(after.clone());
    }
    public
}
