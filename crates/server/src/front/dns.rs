use std::fmt;
use std::net::IpAddr;

use exn::ResultExt;
use futures_util::future::BoxFuture;
use hickory_resolver::TokioResolver;
use hickory_resolver::net::NetError;
use hickory_resolver::proto::rr::{RData, RecordType};

use crate::error::Error;

/// A look that told nothing: a timeout, or a server that failed. Nothing is changed on the strength of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the DNS did not answer")]
pub struct Lost;

/// Who a CAA record lets make certificates, and under which account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// The domain of the authority; none when the record lets nobody.
    pub issuer: Option<String>,
    /// The account it is bound to, if it is.
    pub account: Option<String>,
}

/// What ink asks of the DNS. Names go in and come out in lowercase with no dot at the end.
pub trait Dns: fmt::Debug + Send + Sync {
    /// Where the CNAME at a name leads, if it has one.
    fn cname<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>>;

    /// Its addresses, of both families, following its CNAME.
    fn addresses<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Vec<IpAddr>, Lost>>;

    /// What each of its TXT records says.
    fn text<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Vec<String>, Lost>>;

    /// What its CAA records allow, following its CNAME; `None` when it has none.
    fn caa<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>>;
}

/// The resolver of this machine, and no server a zone names.
pub struct System(TokioResolver);

impl fmt::Debug for System {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("System")
    }
}

impl System {
    /// As `/etc/resolv.conf` says. It keeps no answers: a writer who just made a record must not wait for one ink
    /// remembered.
    ///
    /// # Errors
    /// When the system says no resolver.
    pub fn new() -> exn::Result<Self, Error> {
        let mut builder = TokioResolver::builder_tokio().or_raise(|| Error::Resolver)?;
        builder.options_mut().cache_size = 0;
        Ok(Self(builder.build().or_raise(|| Error::Resolver)?))
    }

    /// The records of a kind at a name; none when it has none, or is no name.
    async fn records(&self, name: &str, kind: RecordType) -> Result<Vec<RData>, Lost> {
        match self.0.lookup(format!("{name}."), kind).await {
            Ok(found) => Ok(found.answers().iter().map(|record| record.data.clone()).collect()),
            Err(error) if Self::none(&error) => Ok(Vec::new()),
            Err(error) => {
                tracing::debug!(name, %kind, %error, "a look in the DNS failed");
                Err(Lost)
            }
        }
    }

    fn none(error: &NetError) -> bool {
        error.is_no_records_found()
    }

    fn plain(name: &str) -> String {
        name.trim_end_matches('.').to_ascii_lowercase()
    }
}

impl Dns for System {
    fn cname<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>> {
        Box::pin(async move {
            let records = self.records(name, RecordType::CNAME).await?;
            Ok(records.into_iter().find_map(|record| match record {
                RData::CNAME(to) => Some(Self::plain(&to.0.to_ascii())),
                _ => None,
            }))
        })
    }

    fn addresses<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Vec<IpAddr>, Lost>> {
        Box::pin(async move {
            let (v4, v6) = tokio::join!(self.records(name, RecordType::A), self.records(name, RecordType::AAAA));
            let found = v4?.into_iter().chain(v6?).filter_map(|record| match record {
                RData::A(address) => Some(IpAddr::V4(address.0)),
                RData::AAAA(address) => Some(IpAddr::V6(address.0)),
                _ => None,
            });
            let mut found: Vec<IpAddr> = found.collect();
            found.sort_unstable();
            Ok(found)
        })
    }

    fn text<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Vec<String>, Lost>> {
        Box::pin(async move {
            let records = self.records(name, RecordType::TXT).await?;
            let said = records.into_iter().filter_map(|record| match record {
                RData::TXT(text) => Some(String::from_utf8_lossy(&text.txt_data.concat()).into_owned()),
                _ => None,
            });
            Ok(said.collect())
        })
    }

    fn caa<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>> {
        Box::pin(async move {
            let records = self.records(name, RecordType::CAA).await?;
            let all: Vec<_> = records
                .into_iter()
                .filter_map(|record| match record {
                    RData::CAA(caa) => Some(caa),
                    _ => None,
                })
                .collect();
            if all.is_empty() {
                return Ok(None);
            }
            let restrictions = all.iter().filter(|caa| caa.tag.eq_ignore_ascii_case("issue"));
            // One that cannot be read lets nobody, as a certificate authority takes it.
            let read = restrictions.map(|caa| match caa.value_as_issue() {
                Ok((issuer, options)) => Issue {
                    issuer: issuer.map(|name| Self::plain(&name.to_ascii())),
                    account: options.iter().find(|pair| pair.key() == "accounturi").map(|pair| pair.value().to_owned()),
                },
                Err(_) => Issue { issuer: None, account: None },
            });
            Ok(Some(read.collect()))
        })
    }
}
