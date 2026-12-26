//! What a writer is shipped of the command line: the commands that are theirs, without those a server runs.

use camino::Utf8Path;
use clap::{Command, CommandFactory as _, ValueEnum as _};

use super::Ink;
use super::completions::Shell;

/// Writes into `folder` what goes with the program: `completions` for each shell, and `man` pages.
///
/// # Errors
/// What the folder did not take.
pub fn ship(folder: &Utf8Path) -> std::io::Result<()> {
    let (completions, man) = (folder.join("completions"), folder.join("man"));
    std::fs::create_dir_all(&completions)?;
    std::fs::create_dir_all(&man)?;
    for shell in Shell::value_variants() {
        std::fs::write(completions.join(shell.file()), shell.script())?;
    }
    clap_mangen::generate_to(commands(), man)
}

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
