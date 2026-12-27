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
pub(super) enum Shell {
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
  ink completions nushell | save -f ~/.config/nushell/autoload/ink.nu
  Add-Content $PROFILE 'ink completions powershell | Out-String | Invoke-Expression'";

    pub fn run(self) -> exn::Result<(), Error> {
        std::io::stdout().lock().write_all(&self.shell.script()).or_raise(|| Error::Reply)
    }
}

impl Shell {
    /// What completes ink's commands in this shell.
    pub fn script(self) -> Vec<u8> {
        let mut command = shipped::commands();
        // Into memory first: the writer of these panics on a pipe that closes.
        let mut out = Vec::new();
        match self {
            Self::Bash => generate(Posix::Bash, &mut command, "ink", &mut out),
            Self::Zsh => generate(Posix::Zsh, &mut command, "ink", &mut out),
            Self::Fish => generate(Posix::Fish, &mut command, "ink", &mut out),
            Self::Elvish => generate(Posix::Elvish, &mut command, "ink", &mut out),
            Self::Powershell => generate(Posix::PowerShell, &mut command, "ink", &mut out),
            Self::Nushell => generate(Nushell, &mut command, "ink", &mut out),
        }
        out
    }

    /// The name each shell looks for.
    pub fn file(self) -> &'static str {
        match self {
            Self::Bash => "ink.bash",
            Self::Zsh => "_ink",
            Self::Fish => "ink.fish",
            Self::Elvish => "ink.elv",
            Self::Powershell => "_ink.ps1",
            Self::Nushell => "ink.nu",
        }
    }
}
