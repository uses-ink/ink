use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener};
use std::os::unix::fs::MetadataExt as _;
use std::process::Command;
use std::time::Duration;

use camino::Utf8Path;
use disk::Inbox;
use exn::ResultExt;
use ink_server::{Error, Keys, Layout, Writers};
use model::{Coded as _, Confine, Why};

use super::found::{Found, Way};
use crate::command::run::Run;
use crate::command::run::section::{Backup, Disk, Writer};
use crate::command::space::{Last, Space};

impl Found {
    pub fn port(way: Way, at: SocketAddr, served: bool) -> Self {
        match TcpListener::bind(at) {
            Ok(_) => Self::Free { way, at },
            Err(error) if error.kind() == ErrorKind::AddrInUse && served => Self::Ours { way, at },
            Err(error) if error.kind() == ErrorKind::AddrInUse => Self::Busy { way, at },
            Err(error) if error.kind() == ErrorKind::PermissionDenied => Self::Low { way, at },
            Err(error) => Self::Unbound { way, at, why: error.to_string() },
        }
    }

    pub fn folder(path: &Utf8Path) -> Self {
        let path = path.to_owned();
        let folder = match std::fs::metadata(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Self::Unmade { path },
            Err(error) => return Self::Unwritable { path, why: error.to_string() },
            Ok(folder) => folder,
        };
        if folder.uid() != rustix::process::geteuid().as_raw() {
            return Self::Foreign { path };
        }
        if let Err(error) = tempfile::tempfile_in(&path) {
            return Self::Unwritable { path, why: error.to_string() };
        }
        let mode = folder.mode() & 0o777;
        if mode.trailing_zeros() >= 6 { Self::Folder { path } } else { Self::Open { path, mode } }
    }

    pub fn layout(layout: &Layout) -> Self {
        match layout.outlook() {
            Ok(outlook) => Self::Layout(outlook),
            Err(error) => Self::Unread { why: Why::of(&error).to_string() },
        }
    }

    /// What there is of writers and their keys that the server cannot read, and so goes on without.
    pub fn bad(layout: &Layout) -> Vec<Self> {
        let writers = Writers::new(layout.clone()).list().map(|all| all.bad);
        let keys = Keys::new(layout.clone()).list().map(|all| all.bad);
        let bad = [writers, keys].into_iter().flat_map(|bad| bad.unwrap_or_else(|error| vec![error]));
        let found = bad.map(|error| match &*error {
            Error::Stray { path } => Self::Stray { path: path.clone() },
            _ => Self::Illegible { why: Why::of(&error).to_string() },
        });
        let there = Writers::new(layout.clone()).list().map(|all| all.there).unwrap_or_default();
        let folders = there.into_iter().map(|(handle, _)| layout.folder(&handle)).filter(|folder| folder.exists());
        let odd = folders.flat_map(|folder| match Inbox::odd(&folder) {
            Ok(names) => names.into_iter().map(|name| Self::Nameless { path: folder.join(name) }).collect(),
            Err(error) => vec![Self::Illegible { why: Why::of(&error).to_string() }],
        });
        let nobody = layout.peopled().is_err().then(|| Self::Unpeopled { path: layout.writers() });
        found.chain(nobody).chain(odd).collect()
    }

    /// Builds an empty folder as the server does when it starts.
    pub fn walls(run: &Run) -> Self {
        let built = run.machine.split(run.build.memory).and_then(|split| {
            let worker = run.worker(split, run.program()?);
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
            runtime.or_raise(|| Error::Start)?.block_on(worker.prove(run.domain.clone()))
        });
        match built {
            Err(error) => Self::NoBuild { why: format!("{:#}", Why::of(&error)), fix: error.help() },
            Ok(_) if run.build.confine == Confine::None => Self::Unconfined,
            Ok(lacks) if run.build.confine == Confine::Most && !lacks.is_empty() => {
                Self::Unheld { lacks: lacks.split_whitespace().collect::<Vec<_>>().join(" ") }
            }
            Ok(_) => Self::Walls,
        }
    }

    /// The disk, and what builds write to.
    pub fn space(layout: &Layout, writer: &Writer, disk: &Disk) -> exn::Result<[Self; 2], Error> {
        let (space, own) = Space::of(layout, writer, disk)?;
        let disk = match space {
            Space { free, spare, .. } if free < spare => Self::Short(space),
            Space { writers: 0, .. } => Self::Tight(space),
            _ => Self::Room(space),
        };
        let builds = match own {
            Some(own) if own.writers == 0 => Self::Filled(own),
            Some(own) => Self::Volume(own),
            None => Self::Beside { path: layout.builds() },
        };
        Ok([disk, builds])
    }

    pub fn clock() -> Self {
        let asked = Command::new("timedatectl").args(["show", "--property=NTPSynchronized", "--value"]).output();
        match asked.ok().filter(|done| done.status.success()).map(|done| done.stdout) {
            Some(said) if said.starts_with(b"yes") => Self::Clock,
            Some(said) if said.starts_with(b"no") => Self::Drifting,
            _ => Self::NoClock,
        }
    }

    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
    pub fn backup(backup: &Backup) -> Self {
        let last = Last::of(backup);
        let ago = last.at.map(|at| Duration::try_from(jiff::Timestamp::now().duration_since(at)).unwrap_or_default());
        match ago {
            None => Self::Never { mark: backup.mark.clone() },
            Some(ago) if last.old => Self::Stale { ago },
            Some(ago) => Self::Backup { ago },
        }
    }
}
