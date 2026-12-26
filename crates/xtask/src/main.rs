//! What ink is checked with, and what makes the files that are made: `cargo xtask --help`.

mod draw;
mod fonts;
mod fuzz;
mod github;
mod image;
mod repo;
mod rule;
mod scratch;
mod step;
mod tool;

use std::io::{Error, Result, Write as _};
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;

use fuzz::Fuzz;
use github::Github;
use repo::Repo;
use step::Step;

/// Checks a change to ink, and makes the files that are made
#[derive(Debug, Parser)]
#[command(name = "cargo xtask", bin_name = "cargo xtask")]
enum Task {
    /// The rules, fmt, clippy and all tests: once, before you send a change
    ///
    /// Needs cargo-nextest, and for the tests ssh, scp, sftp, rsync, git, python3, strace, bash, prlimit and GNU sed.
    Check,
    /// The dependencies: known holes, licences and where they come from
    ///
    /// Asks the network. Needs cargo-deny.
    Audit,
    /// Cuts the fonts of the looks from those their makers publish
    ///
    /// Needs uvx, of uv.
    Fonts,
    /// Draws what ink's own pages show, from crates/home/art
    ///
    /// Needs node and pnpm.
    Draw,
    /// Makes the image of the server, and publishes a site to it
    ///
    /// Needs podman.
    Image,
    /// Runs the targets in fuzz/, one for each core, from where they stopped the last time
    ///
    /// Needs cargo-fuzz and rust's nightly.
    Fuzz {
        /// How long each of them runs
        #[arg(long, default_value_t = 5)]
        minutes: u64,
        /// Which of them; all, when none is named
        targets: Vec<String>,
    },
    /// Says which settings of the repository on GitHub are not as .github/settings.toml has them
    ///
    /// Changes nothing there. Needs gh, signed in as somebody who may see the settings.
    Github,
}

impl Task {
    fn run(&self, root: &Path) -> Result<()> {
        match self {
            Self::Check => {
                let breaches = rule::all(&Repo::read(root)?);
                Self::steps(root, &breaches, Step::CHECK)
            }
            Self::Audit => Self::steps(root, &[], Step::AUDIT),
            Self::Fonts => fonts::Source::cut(root),
            Self::Draw => draw::Art::of(root).draw(&Repo::read(root)?),
            Self::Image => image::Image::of(root).attempt(),
            Self::Fuzz { minutes, targets } => Fuzz::read(root, targets)?.run(*minutes),
            Self::Github => {
                let found = Github::read(root)?.differences()?;
                if found.is_empty() { Ok(()) } else { Err(Error::other(found.join("\n        "))) }
            }
        }
    }

    /// Prints what breaks a rule, then what each step says once it is over, and fails with all that failed.
    fn steps(root: &Path, breaches: &[rule::Breach], steps: &[Step]) -> Result<()> {
        let mut out = std::io::stdout().lock();
        for breach in breaches {
            writeln!(out, "{breach}")?;
        }
        let names = |steps: &[Step]| steps.iter().map(ToString::to_string).collect::<Vec<_>>();
        writeln!(out, "running {}; what they say comes when each is done", names(steps).join(", "))?;
        let failed = Step::all(root, steps, |text| {
            let _ = out.write_all(text);
        });
        let rules = (!breaches.is_empty()).then(|| format!("{} breaches of the rules, above", breaches.len()));
        let failed: Vec<String> = rules.into_iter().chain(names(&failed)).collect();
        if failed.is_empty() { Ok(()) } else { Err(Error::other(failed.join("\nfailed: "))) }
    }
}

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap_or(Path::new("."));
    let Err(error) = Task::parse().run(root) else { return ExitCode::SUCCESS };
    let _ = writeln!(std::io::stderr(), "failed: {error}");
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory as _;

    use super::Task;

    #[test]
    fn the_tasks_are_well_formed() {
        Task::command().debug_assert();
    }
}
