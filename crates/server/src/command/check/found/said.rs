use std::fmt;
use std::time::Duration;

use jiff::Timestamp;
use jiff::tz::TimeZone;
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
            Self::Room(_) | Self::Short(_) | Self::Tight(_) | Self::Promised { .. } => "disk",
            Self::Volume(_) | Self::Filled(_) | Self::Beside { .. } => "builds",
            Self::Clock | Self::Drifting | Self::NoClock => "clock",
            Self::Backup { .. } | Self::Stale { .. } | Self::Never { .. } => "backup",
            Self::Local { .. }
            | Self::Names { .. }
            | Self::Unnamable { .. }
            | Self::Apart { .. }
            | Self::Loop { .. }
            | Self::Numbered { .. }
            | Self::Offline => "dns",
            Self::Secure { .. } | Self::Local443 | Self::Insecure { .. } | Self::Refused { .. } => "https",
            Self::Valid { .. } | Self::Unrenewed { .. } => "certificate",
        }
    }

    fn day(at: Timestamp) -> String {
        TimeZone::UTC.to_datetime(at).strftime("%F").to_string()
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
            Self::Room(space) => write!(
                f,
                "{} free of {}; {} more writers can each fill {}",
                Size(space.free),
                Size(space.total),
                space.writers,
                Size(space.each)
            ),
            Self::Tight(space) => write!(
                f,
                "{} free of {}; no room for one more writer who fills all of theirs, {}",
                Size(space.free),
                Size(space.total),
                Size(space.each)
            ),
            Self::Promised { space, need } => write!(
                f,
                "{} free, {} of it spare; those here may still take {}",
                Size(space.free),
                Size(space.spare),
                Size(*need)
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
            Self::Numbered { domain } => write!(f, "{domain} is an address: no writer's site has a name under it"),
            Self::Offline => f.write_str("not asked, nor the certificate: --offline"),
            Self::Secure { domain, under: true } => {
                write!(f, "asked {domain} and a name under it: both certificates hold")
            }
            Self::Secure { domain, under: false } => write!(f, "asked {domain}: its certificate holds"),
            Self::Local443 => f.write_str("this machine only: no certificate needed"),
            Self::Insecure { .. } => f.write_str("pages go out without TLS"),
            Self::Refused { name, why } => write!(f, "asked {name}: {why}"),
            Self::Valid { name, issuer, ends } => write!(f, "of {name}, from {issuer}, ends {}", Self::day(*ends)),
            Self::Unrenewed { name, issuer, ends, late } => {
                let (ends, late) = (Self::day(*ends), Self::day(*late));
                write!(f, "of {name}, from {issuer}, ends {ends}, and was to be renewed by {late}")
            }
        }
    }
}
