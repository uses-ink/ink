use std::net::IpAddr;

use model::{Front, Handle, Visible};
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

/// What a look at a name found.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Found {
    /// The records lead to the writer and name them: it is theirs.
    Theirs,
    /// There is no record at the name.
    Nothing,
    /// It has an address of its own where a CNAME is to be.
    Address,
    /// The CNAME leads elsewhere.
    Elsewhere(String),
    /// The records name another writer.
    Another(#[serde_as(as = "DisplayFromStr")] Handle),
    /// A bare name with addresses, and no TXT record that names a site.
    Unnamed,
    /// A bare name whose TXT record names them, with no address.
    Unpointed,
    /// Addresses of a bare name that are not this server's.
    Strays(Vec<IpAddr>),
    /// TXT records that name two sites, neither of which has it.
    Several,
    /// The record was made at this name, with what was bought written twice.
    Doubled(String),
    /// The CAA records at this name keep the certificate authority out.
    Forbidden(String),
    /// Too many new names were served for this writer of late.
    Often,
    /// The server serves as many names as it may.
    Full,
    /// The host does not take the name.
    Blocked,
    /// The host took it from them.
    Removed,
    /// The host has names of its kind switched off.
    Off,
    /// The DNS did not answer.
    Silent,
}

impl Found {
    /// What is so, and what to do about it, of the name `of`. `caa` is the value of the CAA record that lets this server
    /// in, and `host` is whom to write to.
    #[must_use]
    pub fn says(&self, of: &Front, caa: &str, host: &str) -> String {
        match self {
            Self::Theirs => format!("{of} leads here"),
            Self::Nothing => "no record yet. a new one can take some minutes".to_owned(),
            Self::Address => {
                "it has A or AAAA records: delete them first. a proxy in front of the name shows as these: turn it off"
                    .to_owned()
            }
            Self::Elsewhere(to) => format!("it points to {} now. change it to this", Visible::line(to)),
            Self::Another(other) => format!("it points to {other} now. change it to this"),
            Self::Unnamed => "the TXT record is missing".to_owned(),
            Self::Unpointed => "there is no ALIAS, A or AAAA record yet".to_owned(),
            Self::Strays(to) => {
                let to: Vec<String> = to.iter().map(ToString::to_string).collect();
                format!("it also leads to {}, which is not here: delete that", to.join(" and "))
            }
            Self::Several => "two _ink records name two sites: keep yours".to_owned(),
            Self::Doubled(at) => format!("the record landed at {at}: give only {} as its name", of.label()),
            Self::Forbidden(at) => format!("{at} lets no certificate be made. add there: CAA {caa}"),
            Self::Often => "too many new names this week. try again in a few days".to_owned(),
            Self::Full => format!("no room for another domain here. write to {host}"),
            Self::Blocked => format!("this server does not take that name. write to {host}"),
            Self::Removed => format!("whoever runs this server took it back. write to {host}"),
            Self::Off => format!("this server has it switched off, and keeps it for you. write to {host}"),
            Self::Silent => "the DNS did not answer. try again in a little while".to_owned(),
        }
    }
}

impl Found {
    /// The same in a few words, for the host's list.
    #[must_use]
    pub fn brief(&self) -> String {
        match self {
            Self::Theirs => "leads here".to_owned(),
            Self::Nothing => "no record".to_owned(),
            Self::Address => "address records".to_owned(),
            Self::Elsewhere(to) => format!("points to {}", Visible::line(to)),
            Self::Another(other) => format!("names {other}"),
            Self::Unnamed => "no TXT".to_owned(),
            Self::Unpointed => "no address".to_owned(),
            Self::Strays(_) => "addresses elsewhere".to_owned(),
            Self::Several => "TXT names two".to_owned(),
            Self::Doubled(_) => "name written twice".to_owned(),
            Self::Forbidden(at) => format!("CAA of {at}"),
            Self::Often => "weekly limit".to_owned(),
            Self::Full => "server full".to_owned(),
            Self::Blocked => "blocked".to_owned(),
            Self::Removed => "removed by host".to_owned(),
            Self::Off => "switched off".to_owned(),
            Self::Silent => "DNS silent".to_owned(),
        }
    }
}
