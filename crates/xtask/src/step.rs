use std::fmt;
use std::path::Path;
use std::process::{Command, Output};

use crate::scratch::Scratch;

/// A cargo command the gate runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The code is formatted.
    Format,
    /// Clippy has nothing to say.
    Lint,
    /// The tests pass.
    Test,
    /// No dependency has a known vulnerability or comes from elsewhere than crates.io.
    Audit,
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cargo {}", self.words().join(" "))
    }
}

impl Step {
    /// What every change must pass, offline.
    pub const CHECK: &[Self] = &[Self::Format, Self::Lint, Self::Test];
    /// What must hold before a release, and once in a while: advisories come out without a change here.
    pub const AUDIT: &[Self] = &[Self::Audit];

    /// Names the folder that programs make theirs in.
    const FOLDER: &str = "TMPDIR";

    /// What cargo is given.
    pub fn words(self) -> &'static [&'static str] {
        match self {
            Self::Format => &["fmt", "--all", "--check"],
            Self::Lint => &["clippy", "--workspace", "--all-targets", "--quiet", "--", "--deny", "warnings"],
            Self::Test => &["nextest", "run", "--workspace", "--status-level", "fail"],
            Self::Audit => &["deny", "--all-features", "check", "advisories", "bans", "licenses", "sources"],
        }
    }

    /// Cargo without what the cargo that runs this says about this package. The build script of `ring` reads that, so
    /// all of ssh would be compiled anew here, and again after.
    pub fn cargo() -> Command {
        let mut cargo = Command::new("cargo");
        for (name, _) in std::env::vars_os() {
            if ["CARGO_PKG_", "CARGO_MANIFEST_"].iter().any(|own| name.as_encoded_bytes().starts_with(own.as_bytes())) {
                cargo.env_remove(name);
            }
        }
        cargo
    }

    /// Runs it to its end. Whoever names a folder for the tests by `TMPDIR` gets that one.
    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it on")]
    fn run(self, root: &Path) -> std::io::Result<Output> {
        let mut cargo = Self::cargo();
        let own = std::env::var_os(Self::FOLDER).is_none();
        let scratch = if self == Self::Test && own { Scratch::made()? } else { None };
        if let Some(scratch) = &scratch {
            cargo.env(Self::FOLDER, scratch.path());
        }
        cargo.args(self.words()).current_dir(root).output()
    }

    /// Runs these steps at once, so the tests run while clippy compiles (cargo's lock keeps their compiles
    /// apart), and gives back those that failed. `shown` gets each step's output whole, in order.
    pub fn all(root: &Path, steps: &[Self], mut shown: impl FnMut(&[u8])) -> Vec<Self> {
        std::thread::scope(|scope| {
            let running: Vec<_> = steps.iter().map(|&step| (step, scope.spawn(move || step.run(root)))).collect();
            let passed = running.into_iter().map(|(step, thread)| {
                let output = match thread.join() {
                    Ok(Ok(output)) => output,
                    Ok(Err(error)) => {
                        shown(format!("cargo could not be run: {error}\n").as_bytes());
                        return (step, false);
                    }
                    Err(panic) => std::panic::resume_unwind(panic),
                };
                shown(&output.stdout);
                shown(&output.stderr);
                (step, output.status.success())
            });
            passed.filter(|(_, passed)| !passed).map(|(step, _)| step).collect()
        })
    }
}
