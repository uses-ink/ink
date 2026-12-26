use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use camino::Utf8PathBuf;
use ink_server::Outlook;
use model::Address;

use crate::command::space::Space;

mod said;
mod verdict;
mod way;

pub use verdict::Verdict;
pub use way::Way;

/// What `check` found of one thing.
#[derive(Debug)]
pub enum Found {
    Settings {
        file: Option<Utf8PathBuf>,
        domain: Address,
    },
    Free {
        way: Way,
        at: SocketAddr,
    },
    Ours {
        way: Way,
        at: SocketAddr,
    },
    Busy {
        way: Way,
        at: SocketAddr,
    },
    Low {
        way: Way,
        at: SocketAddr,
    },
    Unbound {
        way: Way,
        at: SocketAddr,
        why: String,
    },
    Unmade {
        path: Utf8PathBuf,
    },
    Folder {
        path: Utf8PathBuf,
    },
    /// What a start of this ink-server does to the folder.
    Layout(Outlook),
    Unread {
        why: String,
    },
    Stray {
        path: Utf8PathBuf,
    },
    Unpeopled {
        path: Utf8PathBuf,
    },
    /// In what a writer sent, with a name they cannot have given.
    Nameless {
        path: Utf8PathBuf,
    },
    Illegible {
        why: String,
    },
    Foreign {
        path: Utf8PathBuf,
    },
    Open {
        path: Utf8PathBuf,
        mode: u32,
    },
    Unwritable {
        path: Utf8PathBuf,
        why: String,
    },
    Walls,
    Unheld {
        lacks: String,
    },
    Unconfined,
    /// Nothing was built: what was said, and what the failure says to do.
    NoBuild {
        why: String,
        fix: String,
    },
    Room(Space),
    Short(Space),
    Tight(Space),
    /// Builds write to a volume of their own.
    Volume(Space),
    Filled(Space),
    /// They write to the disk of all else.
    Beside {
        path: Utf8PathBuf,
    },
    Clock,
    Drifting,
    NoClock,
    Backup {
        ago: Duration,
    },
    Stale {
        ago: Duration,
    },
    Never {
        mark: Utf8PathBuf,
    },
    Local {
        domain: String,
    },
    Names {
        domain: String,
        at: IpAddr,
    },
    Unnamable {
        name: String,
    },
    Apart {
        at: IpAddr,
        other: IpAddr,
    },
    Loop {
        at: IpAddr,
    },
    Offline,
    Secure {
        domain: Address,
    },
    Local443,
    Insecure,
    Refused {
        name: String,
        why: String,
    },
}

impl Found {
    pub fn verdict(&self) -> Verdict {
        match self {
            Self::Settings { .. }
            | Self::Free { .. }
            | Self::Ours { .. }
            | Self::Unmade { .. }
            | Self::Folder { .. }
            | Self::Layout(Outlook::Same { .. })
            | Self::Walls
            | Self::Room(_)
            | Self::Volume(_)
            | Self::Clock
            | Self::Backup { .. }
            | Self::Local { .. }
            | Self::Local443
            | Self::Names { .. }
            | Self::Secure { .. } => Verdict::Fine,
            Self::Low { .. } | Self::NoClock | Self::Offline => Verdict::Unknown,
            Self::Open { .. }
            | Self::Layout(Outlook::Forward { .. })
            | Self::Nameless { .. }
            | Self::Unheld { .. }
            | Self::Unconfined
            | Self::Tight(_)
            | Self::Filled(_)
            | Self::Beside { .. }
            | Self::Drifting
            | Self::Stale { .. }
            | Self::Never { .. }
            | Self::Apart { .. }
            | Self::Loop { .. }
            | Self::Insecure => Verdict::Odd,
            Self::Busy { .. }
            | Self::Unbound { .. }
            | Self::Foreign { .. }
            | Self::Unwritable { .. }
            | Self::Layout(Outlook::Newer { .. })
            | Self::Stray { .. }
            | Self::Illegible { .. }
            | Self::Unpeopled { .. }
            | Self::Unread { .. }
            | Self::NoBuild { .. }
            | Self::Short(_)
            | Self::Unnamable { .. }
            | Self::Refused { .. } => Verdict::Wrong,
        }
    }
}
