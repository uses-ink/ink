use std::io::Write as _;

use clap::{Args, ValueEnum};
use clap_complete::{Shell as Posix, generate};
use clap_complete_nushell::Nushell;
use exn::ResultExt;

use super::shipped;
use crate::error::Error;

#[derive(Debug, Args)]
pub struct Completions {
    /// The shell they are for.
    shell: Shell,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Shell {
    Bash,
    Zsh,
    Fish,
    Nushell,
    Elvish,
    Powershell,
}

impl Completions {
    /// Where the usual shells look.
    pub const INSTALL: &'static str = "Install them where your shell looks, like:
  ink completions bash > ~/.local/share/bash-completion/completions/ink
  ink completions zsh > ~/.zfunc/_ink
  ink completions fish > ~/.config/fish/completions/ink.fish
  ink completions nushell | save -f ~/.config/nushell/completions/ink.nu";

    pub fn run(self) -> exn::Result<(), Error> {
        let mut command = shipped::commands();
        // Into memory first: the writer of these panics on a pipe that closes.
        let mut out = Vec::new();
        match self.shell {
            Shell::Bash => generate(Posix::Bash, &mut command, "ink", &mut out),
            Shell::Zsh => generate(Posix::Zsh, &mut command, "ink", &mut out),
            Shell::Fish => generate(Posix::Fish, &mut command, "ink", &mut out),
            Shell::Elvish => generate(Posix::Elvish, &mut command, "ink", &mut out),
            Shell::Powershell => generate(Posix::PowerShell, &mut command, "ink", &mut out),
            Shell::Nushell => generate(Nushell, &mut command, "ink", &mut out),
        }
        std::io::stdout().lock().write_all(&out).or_raise(|| Error::Reply)
    }
}
