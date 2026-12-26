use std::fmt;
use std::path::Path;
use std::process::Command;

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
    fn cargo() -> Command {
        let mut cargo = Command::new("cargo");
        for (name, _) in std::env::vars_os() {
            if ["CARGO_PKG_", "CARGO_MANIFEST_"].iter().any(|own| name.as_encoded_bytes().starts_with(own.as_bytes())) {
                cargo.env_remove(name);
            }
        }
        cargo
    }

    /// Runs these steps at once, so the tests run while clippy compiles (cargo's lock keeps their compiles
    /// apart), and gives back those that failed. `shown` gets each step's output whole, in order.
    pub fn all(root: &Path, steps: &[Self], mut shown: impl FnMut(&[u8])) -> Vec<Self> {
        let run = |step: Self| Self::cargo().args(step.words()).current_dir(root).output();
        std::thread::scope(|scope| {
            let running: Vec<_> = steps.iter().map(|&step| (step, scope.spawn(move || run(step)))).collect();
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
