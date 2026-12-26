use exn::{Exn, Frame};
use model::{Blame, Coded};

use super::Error;

impl Coded for Error {
    fn code(&self) -> &'static str {
        self.into()
    }

    fn help(&self) -> String {
        // The group of the account, and for a number without one its own: the folder is its owner's alone.
        if let Self::Group { path, user } = self {
            return format!("chgrp -R \"$(id -g {user} 2>/dev/null || echo {user})\" '{path}'");
        }
        let help = match self {
            Self::Unnoted(_) => "do not run it again for this: see that the file can be written and its disk has room",
            Self::Keep { .. } => {
                "check the folder that is root and its space, and run this as the user the server runs as"
            }
            Self::Illegible { .. } => "give it to the user the server runs as, or put it back from a backup",
            Self::Stray { .. } => {
                "put the folder itself there, not a link, with a handle for its name, or move it away"
            }
            Self::File { .. } => "check its name, and that you may read it",
            Self::Busy { .. } => "stop the other one, or give this one a root of its own",
            Self::Apart { .. } => {
                "keep all that is under root, but for scratch/builds, on one file system that has hard links, like ext4, xfs or btrfs"
            }
            Self::Key => "give one line of a .pub file: ssh-ed25519 AAAA...",
            Self::Several => "give one at a time: run this once for each line",
            Self::Stdin => "give the .pub file by name instead",
            Self::Reply => "whatever reads it closed early, or its disk is full, so it does not have all of it",
            Self::Start => "raise how many threads and files this user may have",
            Self::Taken { .. } => "remove it there first: ink-server keys remove their.pub",
            Self::Stranger => "ink-server keys shows every key",
            Self::Reserved { .. } | Self::Named { .. } => "pick another handle",
            Self::Nobody { .. } => "ink-server writers shows every writer",
            Self::Open { .. } => "ink-server writers close comes first, and can be undone",
            Self::Nowhere { .. } => {
                "give the folder the server runs on as root; the server makes it when it first starts"
            }
            Self::Foreign { .. } => {
                "run this as the user the server runs as, or as root, or what it writes the server cannot read"
            }
            Self::Group { .. } => "give the folder to the user the server runs as, and to their group",
            Self::Closed { .. } => "ink-server writers reopen lets them have the name again",
            Self::Uninvited { .. } => "ink-server invites shows every one",
            Self::Github { .. } => "check that this machine reaches github.url, or set github.ask to false",
            Self::Answered { .. } => "wait a while: a service that is asked too often stops answering for a time",
            Self::Loopback { .. } => "give it a loopback address, like 127.0.0.1:8081: Caddy asks on this machine",
            Self::Domain { .. } => "ink-server domains shows every one, and unblock lifts a block",
            Self::Resolver => "set a nameserver in /etc/resolv.conf, or take domains.listen out",
            Self::Listen { .. } => "pick another port, or stop what listens there",
            Self::Worker { .. } => "check build.program; without it the server builds sites itself",
            Self::Newer { .. } => {
                "run the ink-server that wrote it, or a later one; to go back, restore a backup made before the upgrade"
            }
            Self::Older { .. } => "restart the server: it brings the folder forward as it starts",
            Self::Upgrade { .. } => "put right what the cause says and start again: the upgrade goes on from there",
            Self::Unwell { .. } => "look in its log: journalctl -u ink, or podman logs ink",
            Self::Measure => "say how much builds may take with machine.memory",
            Self::Memory { .. } => "set build.memory lower, or machine.memory higher",
            Self::Slow { .. } => "raise build.time if honest sites hit it",
            Self::Crash => "raise build.memory if honest sites hit it",
            Self::Full => {
                "ink-server check says how much room there is: give builds a larger volume, or free some of the disk"
            }
            Self::Build { .. } => {
                "what it said names the cause; where the system cannot confine builds, build.confine says what to do instead"
            }
        };
        help.to_owned()
    }

    fn blame(&self) -> Blame {
        match self {
            Self::File { .. }
            | Self::Key
            | Self::Several
            | Self::Taken { .. }
            | Self::Stranger
            | Self::Reserved { .. }
            | Self::Named { .. }
            | Self::Nobody { .. }
            | Self::Closed { .. }
            | Self::Uninvited { .. }
            | Self::Loopback { .. }
            | Self::Domain { .. }
            | Self::Nowhere { .. }
            | Self::Foreign { .. }
            | Self::Group { .. }
            | Self::Newer { .. }
            | Self::Older { .. }
            | Self::Memory { .. } => Blame::Usage,
            _ => Blame::Machine,
        }
    }
}

impl Error {
    /// Whether what failed did so because something else keeps a writer's files, which the writer is told as it is.
    pub(crate) fn changing(error: &Exn<Self>) -> bool {
        fn within(frame: &Frame) -> bool {
            frame.error().downcast_ref() == Some(&disk::Error::Changing) || frame.children().iter().any(within)
        }
        within(error.frame())
    }
}
