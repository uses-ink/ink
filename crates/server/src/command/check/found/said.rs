use std::fmt;
use std::time::Duration;

use ink_server::Outlook;
use model::Size;

use super::{Found, Way};

impl Found {
    /// What it is about, in a word.
    pub fn subject(&self) -> &'static str {
        match self {
            Self::Settings { .. } => "settings",
            Self::Free { way, .. }
            | Self::Ours { way, .. }
            | Self::Busy { way, .. }
            | Self::Low { way, .. }
            | Self::Unbound { way, .. } => match way {
                Way::Ssh => "ssh",
                Way::Http => "http",
            },
            Self::Unmade { .. }
            | Self::Folder { .. }
            | Self::Foreign { .. }
            | Self::Open { .. }
            | Self::Unwritable { .. } => "folder",
            Self::Layout(_) | Self::Unread { .. } => "layout",
            Self::Stray { .. } | Self::Illegible { .. } | Self::Unpeopled { .. } | Self::Nameless { .. } => "writers",
            Self::Walls | Self::Unheld { .. } | Self::Unconfined | Self::NoBuild { .. } => "walls",
            Self::Room(_) | Self::Short(_) | Self::Tight(_) => "disk",
            Self::Volume(_) | Self::Filled(_) | Self::Beside { .. } => "builds",
            Self::Clock | Self::Drifting | Self::NoClock => "clock",
            Self::Backup { .. } | Self::Stale { .. } | Self::Never { .. } => "backup",
            Self::Local { .. }
            | Self::Names { .. }
            | Self::Unnamable { .. }
            | Self::Apart { .. }
            | Self::Loop { .. }
            | Self::Offline => "dns",
            Self::Secure { .. } | Self::Local443 | Self::Insecure | Self::Refused { .. } => "https",
        }
    }

    /// What to do about it.
    pub fn fix(&self) -> Option<String> {
        let fix = match self {
            Self::Busy { way: Way::Ssh, .. } => {
                "move what listens there, or set ssh.listen; on a new machine its own sshd has port 22".to_owned()
            }
            Self::Busy { way: Way::Http, .. } => "stop what listens there, or set http.listen".to_owned(),
            Self::Unbound { way, .. } => format!("set {}.listen to an address of this machine", way.as_ref()),
            Self::Foreign { path } => format!("chown -R it to the user the server runs as: {path}"),
            Self::Open { path, .. } => format!("chmod 700 {path}"),
            Self::Unwritable { .. } => "see that its disk is not full or mounted to be read only".to_owned(),
            Self::Layout(Outlook::Forward { .. }) => "back up first: systemctl start ink-backup".to_owned(),
            Self::Layout(Outlook::Newer { .. }) => "run the ink-server that wrote it, or a later one".to_owned(),
            Self::Nameless { .. } => "give it a name that is text, or delete it".to_owned(),
            Self::Unpeopled { .. } => "put right what is named here first: the server does not start".to_owned(),
            Self::Unread { .. } => {
                "see that the file `layout` in the folder can be read, and holds its number".to_owned()
            }
            Self::Stray { .. } => {
                "put the folder itself there, not a link, with a handle for its name, or move it away".to_owned()
            }
            Self::Illegible { .. } => {
                "see that it belongs to the user the server runs as, or put it back from a backup".to_owned()
            }
            Self::Unheld { .. } => {
                "needs Linux 5.19 with landlock and seccomp; build.confine says what to do without".to_owned()
            }
            Self::NoBuild { fix, .. } => fix.clone(),
            Self::Unconfined => "set build.confine to full unless you trust every writer".to_owned(),
            Self::Short(space) => {
                format!("free {} or lower disk.spare", Size(space.spare - space.free.min(space.spare)))
            }
            Self::Tight(_) => "a larger disk, or lower writer.folder, writer.site, writer.repo".to_owned(),
            Self::Filled(_) => "a larger volume, or lower writer.site, writer.cache".to_owned(),
            Self::Beside { path } => format!("if you let in people you do not know, mount a volume at {path}"),
            Self::Drifting => "timedatectl set-ntp true".to_owned(),
            Self::NoClock => "see that something sets the clock of this machine".to_owned(),
            Self::Stale { .. } => "see journalctl -u ink-backup".to_owned(),
            Self::Never { .. } => "systemctl start ink-backup, or touch backup.mark from your own backup".to_owned(),
            Self::Unnamable { name } => {
                let under = if name.starts_with("ink-check.") { "*." } else { "" };
                let domain = name.strip_prefix("ink-check.").unwrap_or(name);
                format!("add an A record, or AAAA, for {under}{domain} with the address of this machine")
            }
            Self::Apart { .. } => "point both records at the same machine".to_owned(),
            Self::Loop { .. } => "see that the records others get have the public address".to_owned(),
            Self::Insecure => "give domain as https:// once something ends TLS before http.listen".to_owned(),
            Self::Refused { .. } => {
                "see that Caddy runs with a certificate for the domain and *. of it, and read its log".to_owned()
            }
            _ => return None,
        };
        Some(fix)
    }

    /// A time as long as it matters here.
    fn long(time: Duration) -> String {
        let hours = time.as_secs() / 3600;
        match hours {
            0 => "less than an hour".to_owned(),
            1..48 => format!("{hours} hours"),
            _ => format!("{} days", hours / 24),
        }
    }
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Settings { file: Some(file), domain } => write!(f, "from {file}, sites under {domain}"),
            Self::Settings { file: None, domain } => write!(f, "no file, sites under {domain}"),
            Self::Free { at, .. } => write!(f, "{at} is free"),
            Self::Ours { at, .. } => write!(f, "{at} is the running server's"),
            Self::Busy { at, .. } => write!(f, "another program listens on {at}"),
            Self::Low { at, .. } => write!(f, "{at} is a low port, which this user may not try"),
            Self::Unbound { at, why, .. } => write!(f, "{at} cannot be listened on: {why}"),
            Self::Unmade { path } => write!(f, "{path} is not there yet: the server makes it when it starts"),
            Self::Folder { path } => write!(f, "{path} is the server's alone"),
            Self::Foreign { path } => write!(f, "{path} belongs to another user"),
            Self::Open { path, mode } => write!(f, "{path} has mode {mode:o}: others may look into it"),
            Self::Unwritable { path, why } => write!(f, "nothing can be written in {path}: {why}"),
            Self::Layout(outlook) => outlook.fmt(f),
            Self::Unread { why } => write!(f, "the number of the folder's layout cannot be read: {why}"),
            Self::Stray { path } => write!(f, "{path} is no folder of a writer: ink goes on without it"),
            Self::Unpeopled { path } => write!(f, "nothing in {path} can be read as a writer"),
            Self::Nameless { path } => write!(f, "{path} is on no site, and its writer cannot see it"),
            Self::Illegible { why } => write!(f, "ink goes on without one it cannot read: {why}"),
            Self::Walls => f.write_str("a build was tried, and is kept to its folders"),
            Self::Unheld { lacks } => write!(f, "builds are not wholly kept to their folders: {lacks}"),
            Self::Unconfined => f.write_str("builds reach every file the server can"),
            Self::NoBuild { why, .. } => write!(f, "nothing can be built here: {why}"),
            Self::Room(space) | Self::Tight(space) => write!(
                f,
                "{} free of {}; {} more writers can each fill {}",
                Size(space.free),
                Size(space.total),
                space.writers,
                Size(space.each)
            ),
            Self::Volume(space) | Self::Filled(space) => write!(
                f,
                "on a volume of their own: {} free of {}; {} more writers can each fill {}",
                Size(space.free),
                Size(space.total),
                space.writers,
                Size(space.each)
            ),
            Self::Beside { .. } => f.write_str(
                "they write to the disk of all else: one that was taken over can fill it, and nobody can send then",
            ),
            Self::Short(space) => {
                write!(f, "{} free, less than disk.spare: nothing is taken from anyone", Size(space.free))
            }
            Self::Clock => f.write_str("set from the network"),
            Self::Drifting => f.write_str("not set from the network: posts that wait for a day come at the wrong time"),
            Self::NoClock => f.write_str("this system does not say whether it is set"),
            Self::Backup { ago } | Self::Stale { ago } => write!(f, "the last one was {} ago", Self::long(*ago)),
            Self::Never { mark } => write!(f, "none has worked yet: there is no {mark}"),
            Self::Local { domain } => write!(f, "{domain} is this machine: browsers find the names under it"),
            Self::Names { domain, at } => {
                write!(f, "asked this machine's resolver: {domain} and names under it are {at}")
            }
            Self::Unnamable { name } => write!(f, "asked this machine's resolver: there is no {name}"),
            Self::Apart { at, other } => write!(f, "the domain is {at}, and names under it are {other}"),
            Self::Loop { at } => write!(f, "this machine's resolver says {at}, which is itself"),
            Self::Offline => f.write_str("not asked, nor the certificate: --offline"),
            Self::Secure { domain } => write!(f, "asked {domain} and a name under it: both certificates hold"),
            Self::Local443 => f.write_str("this machine only: no certificate needed"),
            Self::Insecure => f.write_str("pages go out without TLS"),
            Self::Refused { name, why } => write!(f, "asked {name}: {why}"),
        }
    }
}
