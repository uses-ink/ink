use std::str::FromStr;

use derive_more::Display;
use url::Host;

/// An account on a server others can follow, as people write it: `@wren@social.example`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
#[display("@{name}@{host}")]
pub struct Account {
    name: String,
    /// In the form a browser asks for it.
    host: String,
}

/// A text that is no account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not an account")]
pub struct AccountError;

impl FromStr for Account {
    type Err = AccountError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (name, host) = text.strip_prefix('@').and_then(|rest| rest.split_once('@')).ok_or(AccountError)?;
        let sign = |sign: char| sign.is_alphanumeric() || "_.-".contains(sign);
        match Host::parse(host) {
            Ok(Host::Domain(host)) if !name.is_empty() && name.chars().all(sign) => {
                Ok(Self { name: name.to_owned(), host })
            }
            _ => Err(AccountError),
        }
    }
}

impl Account {
    /// The name it has on its server.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The host of its server.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// Where its server says who it is: what a search for it asks. Built from the setting alone.
    #[must_use]
    pub fn finger(&self) -> String {
        let Self { name, host } = self;
        let resource = format!("acct:{name}@{host}");
        let resource: String = url::form_urlencoded::byte_serialize(resource.as_bytes()).collect();
        format!("https://{host}/.well-known/webfinger?resource={resource}")
    }
}

#[cfg(test)]
mod tests {
    use super::{Account, AccountError};

    #[test]
    fn it_is_a_name_and_a_host_each_after_an_at() {
        let account: Account = "@bo@social.example".parse().unwrap();
        assert_eq!(account.name(), "bo");
        let finger = "https://social.example/.well-known/webfinger?resource=acct%3Abo%40social.example";
        assert_eq!(account.finger(), finger);
        assert_eq!("@Bo_1@Bücher.example".parse::<Account>().unwrap().to_string(), "@Bo_1@xn--bcher-kva.example");
        for no in [
            "@bo",
            "bo@social.example",
            "@@social.example",
            "@bo@",
            "@bo@a.example/x",
            "@bo@a.example:80",
            "@b o@a.example",
            "@bo@127.0.0.1",
            "@bo@c@a.example",
        ] {
            assert_eq!(no.parse::<Account>(), Err(AccountError), "{no}");
        }
    }
}
