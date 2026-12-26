use std::fmt;
use std::str::FromStr;

use serde_with::{DeserializeFromStr, SerializeDisplay};
use url::Host;

use crate::{Address, Quoted};

/// The way in to a server over ssh, as those who send to it type it.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay, DeserializeFromStr)]
pub struct Gate {
    /// As it was parsed: a name in ASCII, so that none looks like another, or an address.
    host: Host,
    /// The port, when it is not the one ssh takes by itself.
    port: Option<u16>,
}

impl Gate {
    /// The user someone new names; all others are one, since the key says who it is.
    pub const JOIN: &'static str = "join";

    /// The branch a site is made from.
    pub const BRANCH: &'static str = "main";

    /// The port ssh takes when none is given.
    const USUAL: u16 = 22;

    /// What a server is written like.
    pub const LIKE: &'static str = "like example.com or example.com:2222";

    /// The one of the server at this domain, on this port.
    #[must_use]
    pub fn new(domain: &Address, port: u16) -> Self {
        Self { host: domain.host_part(), port: Some(port).filter(|&port| port != Self::USUAL) }
    }

    /// The server a git remote is on, when it can only be one of ink: the whole of it, with no user and no path,
    /// which no forge serves.
    #[must_use]
    pub fn of_remote(url: &str) -> Option<Self> {
        let host = match url.strip_prefix("ssh://") {
            Some(rest) => rest.strip_suffix('/')?,
            None => url.strip_suffix(":/")?,
        };
        host.parse().ok()
    }

    /// The server alone, as ssh is told of it and as its files name it: an address of IPv6 has no brackets there,
    /// though it has them where a colon and more follow.
    #[must_use]
    pub fn host(&self) -> String {
        match &self.host {
            Host::Ipv6(address) => address.to_string(),
            host => host.to_string(),
        }
    }

    /// `ssh-keygen -R uses.ink`: forgets the key ssh knew the server by.
    #[must_use]
    pub fn forget(&self) -> String {
        let known = self.port.map(|port| format!("[{}]:{port}", self.host()));
        Quoted::line(&["ssh-keygen", "-R", &known.unwrap_or_else(|| self.host())])
    }

    /// `ssh uses.ink`, and what is asked for after it.
    #[must_use]
    pub fn ssh(&self, words: &[&str]) -> String {
        self.call("ssh", "-p", &[&[self.host().as_str()], words].concat())
    }

    /// `ssh join@uses.ink`
    #[must_use]
    pub fn join(&self) -> String {
        self.call("ssh", "-p", &[&format!("{}@{}", Self::JOIN, self.host())])
    }

    /// `ssh -i ink-job -o 'IdentitiesOnly=yes' 7k2mp-9xqdr@uses.ink status`: signs in with that key alone, under that name.
    #[must_use]
    pub fn once(&self, key: &str, user: &str) -> String {
        let user = format!("{user}@{}", self.host());
        self.call("ssh", "-p", &["-i", key, "-o", "IdentitiesOnly=yes", &user, "status"])
    }

    /// `rsync -r ./blog/ uses.ink:/`: what is in the folder goes there.
    #[must_use]
    pub fn rsync(&self, folder: &str) -> String {
        self.sent(&[&Quoted::path(folder)])
    }

    /// `rsync -r --exclude .git ./blog/ uses.ink:/`: the same of a repository, whose history stays.
    #[must_use]
    pub fn checkout(&self, folder: &str) -> String {
        self.sent(&["--exclude", ".git", &Quoted::path(folder)])
    }

    /// `rsync -r --delete ./blog/ uses.ink:/`: what is there becomes the folder.
    #[must_use]
    pub fn mirror(&self, folder: &str) -> String {
        self.sent(&["--delete", &Quoted::path(folder)])
    }

    fn sent(&self, words: &[&str]) -> String {
        let way = self.port.map(|port| Quoted::line(&["ssh", "-p", &port.to_string()]));
        let way: Vec<&str> = way.iter().flat_map(|way| ["-e", way]).collect();
        Quoted::line(&[&["rsync"], way.as_slice(), &["-r"], words, &[&self.root()]].concat())
    }

    /// `scp post.md uses.ink:/`
    #[must_use]
    pub fn scp(&self, file: &str) -> String {
        self.call("scp", "-P", &[&Quoted::path(file), &self.root()])
    }

    /// `scp -r ./blog/. uses.ink:/`: what is in the folder goes there, from any system.
    #[must_use]
    pub fn whole(&self, folder: &str) -> String {
        self.call("scp", "-P", &["-r", &Quoted::path(&format!("{folder}.")), &self.root()])
    }

    /// `scp -r uses.ink:/ ./copy`: all that is there, back in a folder.
    #[must_use]
    pub fn fetch(&self, folder: &str) -> String {
        self.call("scp", "-P", &["-r", &self.root(), &Quoted::path(folder)])
    }

    /// `scp *.md uses.ink:/`: every file here that ends so. The star is for the shell, and has no quotes.
    #[must_use]
    pub fn every(&self, ending: &str) -> String {
        let port = self.port.map(|port| format!("-P {port} ")).unwrap_or_default();
        format!("scp {port}*.{ending} {}", Quoted::line(&[&self.root()]))
    }

    /// `echo '# hi' | ssh uses.ink hi.md`
    #[must_use]
    pub fn pipe(&self, text: &str, file: &str) -> String {
        [Quoted::line(&["echo", text]), self.ssh(&[file])].join(" | ")
    }

    /// `git push uses.ink:/ main`
    #[must_use]
    pub fn push(&self) -> String {
        Quoted::line(&["git", "push", &self.remote(), Self::BRANCH])
    }

    /// `sftp uses.ink`
    #[must_use]
    pub fn sftp(&self) -> String {
        self.call("sftp", "-P", &[&self.host.to_string()])
    }

    /// `uses.ink:/`, as git names a repository. That way of writing it has no room for a port.
    #[must_use]
    pub fn remote(&self) -> String {
        self.port.map_or_else(|| self.root(), |port| format!("ssh://{}:{port}/", self.host))
    }

    fn root(&self) -> String {
        format!("{}:/", self.host)
    }

    /// A program told the port with this flag, if it has to be.
    fn call(&self, program: &str, flag: &str, words: &[&str]) -> String {
        let port = self.port.map(|port| port.to_string());
        let port: Vec<&str> = port.iter().flat_map(|port| [flag, port]).collect();
        Quoted::line(&[&[program], port.as_slice(), words].concat())
    }
}

/// A text that names no server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a server, {}", Gate::LIKE)]
pub struct GateError;

impl FromStr for Gate {
    type Err = GateError;

    #[expect(clippy::disallowed_methods, reason = "a server's own way of writing: the port is after the last colon")]
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (name, port) = match text.rsplit_once(':').filter(|(name, _)| !name.ends_with(':')) {
            Some((name, port)) if !port.ends_with(']') => (name, Some(port.parse().map_err(|_| GateError)?)),
            _ => (text, None),
        };
        let host = Host::parse(name).map_err(|_| GateError)?;
        let sound = match &host {
            // None that a program takes for a flag, and none that a shell or an eye makes something else of.
            Host::Domain(domain) => {
                !domain.starts_with('-')
                    && domain.bytes().any(|byte| byte.is_ascii_alphanumeric())
                    && domain.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.'))
            }
            // `1` is an address too, and nobody who wrote it meant one.
            Host::Ipv4(address) => address.to_string() == name,
            Host::Ipv6(_) => true,
        };
        if !sound || port == Some(0) {
            return Err(GateError);
        }
        Ok(Self { host, port: port.filter(|&port| port != Self::USUAL) })
    }
}

impl fmt::Display for Gate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.host.fmt(f)?;
        self.port.map_or(Ok(()), |port| write!(f, ":{port}"))
    }
}

mod bring;
#[cfg(test)]
mod tests;
