//! What the commands of a host did, and when, for hosts to find out later: a command is a process of its own, which
//! the server's log, journald's or a container's, does not hear.

use std::fmt;
use std::fs::OpenOptions;
use std::io::{self, Write as _};
use std::os::unix::fs::{FileExt as _, OpenOptionsExt as _};

use camino::Utf8PathBuf;
use disk::whole;
use jiff::Timestamp;
use model::{Handle, Size};

use crate::layout::Layout;

/// Something a command of the host did: what, and to whom or to what. Never who did it, no key and no invite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed<'a> {
    /// Shut a writer out.
    Closed(&'a Handle),
    /// Let one back in.
    Reopened(&'a Handle),
    /// Deleted what one had.
    Deleted(&'a Handle),
    /// Started to write one out.
    Exporting(&'a Handle),
    /// Wrote all of one out.
    Exported(&'a Handle),
    /// Did not get to the end of writing one out.
    Unexported(&'a Handle),
    /// Did not get to the end of deleting what one had.
    Undeleted(&'a Handle),
    /// Gave one this much room, or what everyone has.
    Room(&'a Handle, Option<Size>),
    /// Let a key in, by its fingerprint.
    Added(&'a Handle, &'a str),
    /// Took a key off.
    Removed(&'a Handle, &'a str),
    /// Made an invite.
    Invited,
    /// Took one back.
    Uninvited,
    /// Took a domain from a writer.
    Taken(&'a str, &'a Handle),
    /// Blocked a domain and all under it.
    Blocked(&'a str),
    /// Lifted a block.
    Unblocked(&'a str),
}

impl fmt::Display for Deed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed(handle) => write!(f, "closed {handle}"),
            Self::Reopened(handle) => write!(f, "reopened {handle}"),
            Self::Deleted(handle) => write!(f, "deleted {handle}"),
            Self::Exporting(handle) => write!(f, "began to export {handle}"),
            Self::Exported(handle) => write!(f, "exported {handle}"),
            Self::Unexported(handle) => write!(f, "stopped halfway through exporting {handle}"),
            Self::Undeleted(handle) => write!(f, "stopped halfway through deleting {handle}"),
            Self::Room(handle, Some(size)) => write!(f, "gave {handle} {size} of room"),
            Self::Room(handle, None) => write!(f, "gave {handle} the room everyone has"),
            Self::Added(handle, print) => write!(f, "added the key {print} to {handle}"),
            Self::Removed(handle, print) => write!(f, "removed the key {print} from {handle}"),
            Self::Invited => f.write_str("made an invite"),
            Self::Uninvited => f.write_str("took an invite back"),
            Self::Taken(domain, handle) => write!(f, "took from {handle} what they had at {domain}"),
            Self::Blocked(domain) => write!(f, "blocked {domain}"),
            Self::Unblocked(domain) => write!(f, "unblocked {domain}"),
        }
    }
}

impl Layout {
    /// The log of what the host's commands did.
    #[must_use]
    pub fn host_log(&self) -> Utf8PathBuf {
        self.root().join("host.log")
    }

    /// Adds a line for each deed, with the time `now`, and waits until they are safe on the disk. A line that was cut
    /// off, by a full disk say, is ended first.
    ///
    /// # Errors
    /// When the log cannot be written.
    pub fn note(&self, deeds: &[Deed<'_>], now: Timestamp) -> io::Result<()> {
        let path = self.host_log();
        let mut log = OpenOptions::new().read(true).append(true).create(true).mode(0o600).open(&path)?;
        let mut last = *b"\n";
        if let Some(at) = log.metadata()?.len().checked_sub(1) {
            log.read_exact_at(&mut last, at)?;
        }
        // Not cut back to where it was: another command may have added a line since.
        let mut start = if last == *b"\n" { "" } else { "\n" };
        for deed in deeds {
            // In one piece, so that of two commands at once neither cuts the other's line.
            log.write_all(format!("{start}{now:.0} {deed}\n").as_bytes())?;
            start = "";
        }
        log.sync_data()?;
        whole::settle(&path)
    }
}
