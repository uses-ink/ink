use std::net::IpAddr;

use url::{Host, Url};

use super::Address;

/// How one gets there.
impl Address {
    /// Whether it is reached over `https`.
    #[must_use]
    pub fn secure(&self) -> bool {
        self.0.scheme() == "https"
    }

    /// The port it is reached at, written or the one of its scheme.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.0.port_or_known_default().unwrap_or_default()
    }

    /// The host, when it is a number and not a name: no name can stand under one.
    #[must_use]
    pub fn ip(&self) -> Option<IpAddr> {
        match self.0.host()? {
            Host::Ipv4(ip) => Some(ip.into()),
            Host::Ipv6(ip) => Some(ip.into()),
            Host::Domain(_) => None,
        }
    }

    /// The address of a server on this machine.
    #[must_use]
    pub fn local(port: u16) -> Option<Self> {
        let mut url = Url::parse("http://localhost").ok()?;
        url.set_port(Some(port)).ok()?;
        Some(Self(url))
    }
}
