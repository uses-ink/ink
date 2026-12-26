use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use camino::Utf8PathBuf;
use ink_server::Outlook;
use jiff::Timestamp;
use model::Address;

use crate::command::space::Space;

mod fix;
mod said;
mod verdict;
mod way;

pub use verdict::Verdict;
pub use way::Way;

/// What `check` found of one thing.
#[derive(Debug, strum::IntoStaticStr)]
#[strum(serialize_all = "kebab-case")]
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
    /// What is free would not hold `need` bytes, which the writers who are here may still come to fill.
    Promised {
        space: Space,
        need: u64,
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
    /// The domain is an address, which has no names under it.
    Numbered {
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
        under: bool,
    },
    Local443,
    /// Without TLS; `inside` when only this machine or a network of its own is told where it is.
    Insecure {
        inside: bool,
    },
    Refused {
        name: String,
        why: String,
    },
    /// The certificate that is shown ends on that day, and there is time to renew it.
    Valid {
        name: String,
        issuer: String,
        ends: Timestamp,
    },
    /// Its renewal should have happened by `late`, and has not.
    Unrenewed {
        name: String,
        issuer: String,
        ends: Timestamp,
        late: Timestamp,
    },
}

impl Found {
    /// The last day of the certificate it is about.
    pub fn ends(&self) -> Option<Timestamp> {
        match self {
            Self::Valid { ends, .. } | Self::Unrenewed { ends, .. } => Some(*ends),
            _ => None,
        }
    }
}
