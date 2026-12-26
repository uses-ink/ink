use url::Host;

use super::Address;
use crate::Handle;

impl Address {
    /// The handle in a host name a browser asks for, when this is the domain sites live under.
    #[must_use]
    pub fn handle(&self, host: &str) -> Option<Handle> {
        let Host::Domain(name) = Self::host(host)? else { return None };
        let (handle, under) = name.split_once('.')?;
        // Asked on every request: the name is read once, not put together again to be compared.
        (self.0.domain()? == under).then(|| handle.parse().ok())?
    }

    /// The address of a writer's site, when this is the domain sites live under; `None` when it is a bare number,
    /// which has no names under it.
    #[must_use]
    pub fn under(&self, handle: &Handle) -> Option<Self> {
        let mut url = self.0.clone();
        url.set_host(Some(&format!("{handle}.{}", self.0.domain()?))).ok()?;
        Some(Self(url))
    }

    /// Whether a site of this writer under this domain is at that host. Nothing is parsed or copied for it.
    #[must_use]
    pub fn holds(&self, handle: &Handle, host: &str) -> bool {
        let host = host.strip_suffix('.').unwrap_or(host);
        let own = self.0.domain().zip(host.split_once('.'));
        own.is_some_and(|(domain, (name, under))| {
            name.eq_ignore_ascii_case(handle.as_str()) && under.eq_ignore_ascii_case(domain)
        })
    }
}
