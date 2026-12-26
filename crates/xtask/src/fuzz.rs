use std::collections::BTreeMap;
use std::io::{Error, Result, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use serde::Deserialize;

use crate::tool::Tool;

/// The targets in `fuzz/`, each run for a while from where it stopped the last time.
pub struct Fuzz {
    folder: PathBuf,
    targets: BTreeMap<String, Limits>,
}

/// How one target is run, as `package.metadata.targets` of `fuzz/Cargo.toml` has it.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Limits {
    /// The longest input tried.
    longest: usize,
    /// Whether it begins with short ones and goes on to longer.
    grows: bool,
    /// Folders of examples to begin from, from `fuzz/`.
    seeds: Vec<String>,
}

impl Default for Limits {
    fn default() -> Self {
        Self { longest: 4096, grows: true, seeds: Vec::new() }
    }
}

#[derive(Deserialize)]
struct Manifest {
    package: Package,
    bin: Vec<Bin>,
}

#[derive(Deserialize)]
struct Package {
    metadata: Metadata,
}

#[derive(Deserialize)]
struct Metadata {
    #[serde(default)]
    targets: BTreeMap<String, Limits>,
}

#[derive(Deserialize)]
struct Bin {
    name: String,
}

impl Fuzz {
    /// Those with these names; all when none is named.
    pub fn read(root: &Path, named: &[String]) -> Result<Self> {
        let folder = root.join("fuzz");
        let mut all = Self::parse(&std::fs::read_to_string(folder.join("Cargo.toml"))?)?;
        for name in named {
            if !all.contains_key(name) {
                let known: Vec<_> = all.keys().map(String::as_str).collect();
                return Err(Error::other(format!("{name} is no target, which are: {}", known.join(", "))));
            }
        }
        all.retain(|name, _| named.is_empty() || named.contains(name));
        Ok(Self { folder, targets: all })
    }

    fn parse(manifest: &str) -> Result<BTreeMap<String, Limits>> {
        let Manifest { package, bin } = toml::from_str(manifest).map_err(Error::other)?;
        let mut limits = package.metadata.targets;
        let all = bin.into_iter().map(|bin| (limits.remove(&bin.name).unwrap_or_default(), bin.name));
        let all = all.map(|(limits, name)| (name, limits)).collect();
        match limits.keys().next() {
            Some(name) => Err(Error::other(format!("fuzz/Cargo.toml has limits for {name}, which is no target"))),
            None => Ok(all),
        }
    }

    /// Runs them, one for each core, and fails with those that found something.
    pub fn run(&self, minutes: u64) -> Result<()> {
        // Once for all, or each would wait for the build of another.
        Tool(self.cargo("build").args(["--features", "run"])).shown()?;
        let waiting = Mutex::new(self.targets.iter());
        let broke = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..std::thread::available_parallelism().map_or(1, usize::from) {
                scope.spawn(|| {
                    while let Some((name, limits)) = Self::next(&waiting) {
                        let found = self.one(name, limits, minutes).err();
                        let mut out = std::io::stdout().lock();
                        let _ = match &found {
                            None => writeln!(out, "ok     {name}"),
                            Some(error) => writeln!(out, "broke  {name}\n{error}"),
                        };
                        if found.is_some() {
                            broke.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(name.clone());
                        }
                    }
                });
            }
        });
        let broke = broke.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner);
        if broke.is_empty() {
            return Ok(());
        }
        Err(Error::other(format!("{}: what broke them is in fuzz/artifacts", broke.join(", "))))
    }

    fn next<T>(waiting: &Mutex<impl Iterator<Item = T>>) -> Option<T> {
        waiting.lock().unwrap_or_else(std::sync::PoisonError::into_inner).next()
    }

    fn one(&self, name: &str, limits: &Limits, minutes: u64) -> Result<()> {
        let corpus = format!("corpus/{name}");
        std::fs::create_dir_all(self.folder.join(&corpus))?;
        let mut cargo = self.cargo("run");
        cargo.args(["--features", "run", name, &corpus]).args(&limits.seeds).arg("--");
        cargo.arg(format!("-max_total_time={}", minutes * 60)).arg(format!("-max_len={}", limits.longest));
        // An input that takes this long is found as well: seconds, and as much memory as a small machine has.
        cargo.args(["-timeout=25", "-rss_limit_mb=4096"]);
        if !limits.grows {
            cargo.arg("-len_control=0");
        }
        Tool(&mut cargo).said().map(drop)
    }

    fn cargo(&self, word: &str) -> Command {
        let mut cargo = Command::new("cargo");
        cargo.current_dir(&self.folder).args(["+nightly", "fuzz", word]);
        cargo
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Fuzz;

    #[test]
    fn a_target_has_the_limits_said_or_those_of_all() {
        let manifest = |of: &str| {
            format!(
                "[package]\n[package.metadata]\ntargets.{of} = {{ longest = 160, grows = false }}\n[[bin]]\nname = \"a\"\n[[bin]]\nname = \"b\""
            )
        };
        let all = Fuzz::parse(&manifest("a")).unwrap();
        assert_eq!((all["a"].longest, all["a"].grows), (160, false));
        assert_eq!((all["b"].longest, all["b"].grows), (4096, true));
        assert!(Fuzz::parse(&manifest("gone")).unwrap_err().to_string().contains("gone, which is no target"));
    }

    #[test]
    fn those_of_this_repository_are_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        assert_eq!(Fuzz::read(root, &["markdown".to_owned()]).unwrap().targets.len(), 1);
        assert!(Fuzz::read(root, &["markdwon".to_owned()]).is_err());
    }
}
