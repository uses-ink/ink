use ink_server::Outlook;
use model::Size;

use super::{Found, Way};

impl Found {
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
            Self::Tight(_) | Self::Promised { .. } => {
                "a larger disk, or lower writer.folder, writer.site, writer.repo".to_owned()
            }
            Self::Filled(_) => "a larger volume, or lower writer.site, writer.cache".to_owned(),
            Self::Beside { path } => format!("if you let in people you do not know, mount a volume at {path}"),
            Self::Drifting => "timedatectl set-ntp true".to_owned(),
            Self::NoClock => "see that something sets the clock of this machine".to_owned(),
            Self::Stale { .. } => "see journalctl -u ink-backup".to_owned(),
            Self::Never { .. } => {
                "to have it watched, systemctl start ink-backup, or touch backup.mark from your own backup".to_owned()
            }
            Self::Unnamable { name } => {
                let under = if name.starts_with("ink-check.") { "*." } else { "" };
                let domain = name.strip_prefix("ink-check.").unwrap_or(name);
                format!("add an A record, or AAAA, for {under}{domain} with the address of this machine")
            }
            Self::Numbered { .. } => "give domain as a name, for writers to have sites under it".to_owned(),
            Self::Apart { .. } => "point both records at the same machine".to_owned(),
            Self::Loop { .. } => "see that the records others get have the public address".to_owned(),
            Self::Insecure { .. } => "give domain as https:// once something ends TLS before http.listen".to_owned(),
            Self::Refused { .. } => {
                "see that what ends TLS there runs, with a certificate for that name; an authority of your own goes \
                 among this machine's certificates"
                    .to_owned()
            }
            Self::Unrenewed { name, .. } => format!("renew it where it is held, at whatever ends TLS for {name}"),
            _ => return None,
        };
        Some(fix)
    }
}
