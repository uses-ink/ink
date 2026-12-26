use std::net::{IpAddr, ToSocketAddrs as _};
use std::time::Duration;

use model::{Address, Handle};
use ureq::Agent;

use super::found::Found;

/// What is asked over the network, of the host's own names alone.
impl Found {
    /// A name under the domain that stands for every writer's.
    const PROBE: &str = "ink-check";
    /// The longest one answer may take.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Whether it is this machine's own name, under which browsers find every name themselves.
    fn local(domain: &Address) -> bool {
        let name = domain.name();
        name == "localhost" || name.ends_with(".localhost")
    }

    fn under(domain: &Address) -> Option<Address> {
        domain.under(&Self::PROBE.parse::<Handle>().ok()?)
    }

    fn address(name: &str) -> Option<IpAddr> {
        let mut found: Vec<_> = (name, 0).to_socket_addrs().ok()?.map(|at| at.ip()).collect();
        found.sort_unstable();
        found.first().copied()
    }

    pub fn names(domain: &Address) -> Self {
        let bare = domain.name();
        if Self::local(domain) {
            return Self::Local { domain: bare };
        }
        let under = Self::under(domain).map(|under| under.name()).unwrap_or_default();
        let Some(at) = Self::address(&bare) else { return Self::Unnamable { name: bare } };
        match Self::address(&under) {
            None => Self::Unnamable { name: under },
            Some(other) if other != at => Self::Apart { at, other },
            Some(_) if at.is_loopback() => Self::Loop { at },
            Some(_) => Self::Names { domain: bare, at },
        }
    }

    /// Asks the domain and a name under it for a page: any answer says that the certificate holds.
    pub fn https(domain: &Address) -> Self {
        if !domain.secure() {
            return if Self::local(domain) { Self::Local443 } else { Self::Insecure };
        }
        let config = Agent::config_builder().timeout_global(Some(Self::PATIENCE));
        let agent: Agent = config.http_status_as_error(false).max_redirects(0).build().into();
        for asked in [Some(domain.clone()), Self::under(domain)].into_iter().flatten() {
            if let Err(error) = agent.get(asked.to_string()).call() {
                return Self::Refused { name: asked.to_string(), why: error.to_string() };
            }
        }
        Self::Secure { domain: domain.clone() }
    }
}
