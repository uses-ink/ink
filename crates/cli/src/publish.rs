use std::process::{Command, Stdio};

use camino::Utf8Path;
use model::{Gate, Name, Report, Special};
use site::{Built, Class};

/// How a folder is sent to its server, when something says which: its settings, or else the git remote of it
/// named `ink`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publish<'a> {
    folder: &'a Utf8Path,
    to: Option<(Gate, From)>,
    /// Whether no writing of it is left out.
    whole: bool,
}

/// Who named the server, which a writer is told: a folder from someone else names theirs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum From {
    Settings,
    Remote,
}

impl<'a> Publish<'a> {
    /// The remote of a repository that is believed: any other was put there for something else.
    const REMOTE: &'static str = "remote.ink.url";

    /// That of `folder`, built into this.
    pub fn of(folder: &'a Utf8Path, built: &Built) -> Self {
        let settings = || built.server.clone().map(|gate| (gate, From::Settings));
        let to = settings().or_else(|| Self::remote(folder).map(|gate| (gate, From::Remote)));
        Self { folder, to, whole: Self::whole(&built.report) }
    }

    fn whole(report: &Report) -> bool {
        !report.files().iter().any(|file| Self::lost(&file.name, &file.fate))
    }

    /// Whether this is a writing that is not on the site for a mistake in it.
    pub fn lost(name: &Name, fate: &model::Fate) -> bool {
        let writing = match name {
            Name::Path(path) => matches!(Class::of(path), Ok(Class::Writing(_))),
            Name::Other(_) => false,
        };
        writing && matches!(fate, model::Fate::Skipped(_))
    }

    /// Only of a folder that is a repository itself: one inside it would be sent to where the whole belongs. No
    /// git and no such remote both mean that nothing is known here.
    fn remote(folder: &Utf8Path) -> Option<Gate> {
        if !folder.join(".git").exists() {
            return None;
        }
        let mut git = Command::new("git");
        git.arg("-C").arg(folder).args(["config", "--null", "--get", Self::REMOTE]);
        let url = git.stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        let url = String::from_utf8(url.stdout).ok()?;
        Gate::of_remote(url.strip_suffix('\0')?)
    }

    /// The server it goes to, if something says which.
    pub fn server(&self) -> Option<&Gate> {
        self.to.as_ref().map(|(gate, _)| gate)
    }

    /// Who says where, the command that sends the folder there and what it does, if the server is known. None while a
    /// writing of it is left out, which is to be put right first.
    pub fn step(&self) -> Option<(String, (String, &'static str))> {
        let (gate, from) = self.to.as_ref().filter(|_| self.whole)?;
        let says = match from {
            From::Settings => format!("{} sends this folder to {gate}", Special::Settings),
            From::Remote => format!("your git remote ink sends this folder to {gate}"),
        };
        let folder = format!("{}/", self.folder.as_str().trim_end_matches('/'));
        let repository = self.folder.join(".git").exists();
        let send = if repository { gate.checkout(&folder) } else { gate.rsync(&folder) };
        Some((says, (send, "publish it")))
    }
}
