use model::{Handle, Visible};
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

/// What a look at a name found.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Found {
    /// The CNAME leads to the writer: it is theirs.
    Theirs,
    /// There is no record at the name.
    Nothing,
    /// It has an address of its own and no CNAME.
    Address,
    /// The CNAME leads elsewhere.
    Elsewhere(String),
    /// The CNAME leads to another writer.
    Another(#[serde_as(as = "DisplayFromStr")] Handle),
    /// The CAA records at this name keep the certificate authority out.
    Forbidden(String),
    /// Too many new names were served for this writer of late.
    Often,
    /// The server serves as many names as it may.
    Full,
    /// The host does not take the name.
    Blocked,
    /// The DNS did not answer.
    Silent,
}

impl Found {
    /// What is so, and what to do about it, of the name `at` that should lead to `target`. `caa` is the value of the
    /// CAA record that lets this server in.
    #[must_use]
    pub fn says(&self, at: &str, target: &str, caa: &str) -> String {
        match self {
            Self::Theirs => format!("{at} leads here"),
            Self::Nothing => "no record there yet. a new one can take some minutes".to_owned(),
            Self::Address => {
                "it has an address record: delete its A and AAAA, turn any proxy off, add the CNAME".to_owned()
            }
            Self::Elsewhere(to) => format!("it leads to {}: set its CNAME to {target}", Visible::line(to)),
            Self::Another(other) => format!("it leads to {other}, another site: set its CNAME to {target}"),
            Self::Forbidden(at) => format!("the CAA of {at} keeps the certificate out. add there: CAA {caa}"),
            Self::Often => "too many new names this week: try again in a few days".to_owned(),
            Self::Full => "this server has no room for another domain: write to whoever runs it".to_owned(),
            Self::Blocked => "this server does not take that name: write to whoever runs it".to_owned(),
            Self::Silent => "the DNS did not answer: try again in a little while".to_owned(),
        }
    }
}
