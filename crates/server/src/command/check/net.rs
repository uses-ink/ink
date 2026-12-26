use std::collections::BTreeSet;
use std::net::{IpAddr, ToSocketAddrs as _};
use std::time::Duration;

use jiff::Timestamp;
use model::{Address, Handle};

use super::certificate::Shown;
use super::found::Found;

#[cfg(test)]
mod tests;

/// What is asked over the network, of the host's own names alone.
impl Found {
    /// A name under the domain that stands for every writer's.
    const PROBE: &str = "ink-check";
    /// The longest one handshake may take. One with a server of one's own takes well under a second, and one that takes
    /// ten is one that readers have given up on.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Whether it is this machine's own name, under which browsers find every name themselves.
    fn local(domain: &Address) -> bool {
        let name = domain.name();
        name == "localhost" || name.ends_with(".localhost")
    }

    fn under(domain: &Address) -> Option<Address> {
        domain.under(&Self::PROBE.parse::<Handle>().ok()?)
    }

    /// All the addresses of both families that this machine's resolver has for it.
    fn addresses(asked: &Address) -> BTreeSet<IpAddr> {
        if let Some(ip) = asked.ip() {
            return BTreeSet::from([ip]);
        }
        let found = (asked.name(), 0).to_socket_addrs();
        found.map(|found| found.map(|at| at.ip()).collect()).unwrap_or_default()
    }

    /// Whether an address is of this machine or of a network of one's own, which no public authority vouches for.
    fn inside(at: IpAddr) -> bool {
        match at {
            IpAddr::V4(at) => at.is_loopback() || at.is_private() || at.is_link_local(),
            IpAddr::V6(at) => at.is_loopback() || at.is_unique_local() || at.is_unicast_link_local(),
        }
    }

    pub fn names(domain: &Address) -> Self {
        if Self::local(domain) {
            return Self::Local { domain: domain.name() };
        }
        let Some(under) = Self::under(domain) else { return Self::Numbered { domain: domain.name() } };
        Self::resolved((domain, &Self::addresses(domain)), (&under, &Self::addresses(&under)))
    }

    /// What the two sets of addresses say. They may differ, as behind a balancer, as long as they share one.
    fn resolved(bare: (&Address, &BTreeSet<IpAddr>), under: (&Address, &BTreeSet<IpAddr>)) -> Self {
        let Some(&at) = bare.1.first() else { return Self::Unnamable { name: bare.0.name() } };
        let Some(&other) = under.1.first() else { return Self::Unnamable { name: under.0.name() } };
        if bare.1.is_disjoint(under.1) {
            Self::Apart { at, other }
        } else if bare.1.iter().all(IpAddr::is_loopback) {
            Self::Loop { at }
        } else {
            Self::Names { domain: bare.0.name(), at }
        }
    }

    /// What there is to say of a domain without TLS: nothing is wrong with one that only its own network reaches.
    fn plain(domain: &Address, at: &BTreeSet<IpAddr>) -> Self {
        if Self::local(domain) {
            Self::Local443
        } else {
            Self::Insecure { inside: !at.is_empty() && at.iter().all(|&at| Self::inside(at)) }
        }
    }

    /// Whether the domain and a name under it answer over TLS, and then how long the certificate shown there has left:
    /// of the two, the one that is to be renewed first.
    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
    pub fn secured(domain: &Address) -> Vec<Self> {
        if !domain.secure() {
            return vec![Self::plain(domain, &Self::addresses(domain))];
        }
        let shown = |asked: &Address| {
            let shown = Shown::at(asked, Self::PATIENCE);
            shown.map_err(|error| Self::Refused { name: asked.to_string(), why: error.to_string() })
        };
        let under = Self::under(domain);
        let first = shown(domain).and_then(|bare| {
            let Some(under) = &under else { return Ok(bare) };
            Ok(std::cmp::min_by_key(bare, shown(under)?, Shown::late))
        });
        match first {
            Ok(first) => {
                let secure = Self::Secure { domain: domain.clone(), under: under.is_some() };
                vec![secure, first.found(Timestamp::now())]
            }
            Err(refused) => vec![refused],
        }
    }
}
