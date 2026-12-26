use std::net::IpAddr;

use axum::http::{HeaderMap, HeaderName};
use ipnet::IpNet;

use crate::crowd::Place;

/// Who may say whose a request is: what stands before the server on this machine, and what the host names.
#[derive(Debug, Clone, Copy, Default)]
pub struct Proxy(pub Option<IpNet>);

impl Proxy {
    /// Where a proxy writes who asked it. The last one is what it saw itself; those before are what it was told.
    const FOR: HeaderName = HeaderName::from_static("x-forwarded-for");

    /// Where who asks is: at the other end of the connection, or where the proxy there says.
    pub fn place(self, peer: IpAddr, headers: &HeaderMap) -> Place {
        self.reader(peer, headers).unwrap_or_else(|| peer.into())
    }

    /// The same; `None` when only a proxy is known, and it does not say.
    pub fn reader(self, peer: IpAddr, headers: &HeaderMap) -> Option<Place> {
        let peer = peer.to_canonical();
        let believed = peer.is_loopback() || self.0.is_some_and(|proxy| proxy.contains(&peer));
        if believed { Self::said(headers) } else { Some(peer) }.map(Place::from)
    }

    fn said(headers: &HeaderMap) -> Option<IpAddr> {
        let last = headers.get_all(Self::FOR).iter().next_back()?.to_str().ok()?;
        last.split(',').next_back()?.trim().parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use axum::http::{HeaderMap, HeaderValue};

    use super::Proxy;
    use crate::crowd::Place;

    /// Where someone is taken to be who comes from `peer` with these headers, when the proxy is in 10.0.0.0/8.
    fn place(peer: &str, said: &[&'static str]) -> Place {
        let proxy = Proxy(Some("10.0.0.0/8".parse().unwrap()));
        let headers = said.iter().map(|said| (Proxy::FOR, HeaderValue::from_static(said)));
        proxy.place(peer.parse().unwrap(), &headers.collect::<HeaderMap>())
    }

    fn at(address: &str) -> Place {
        address.parse::<IpAddr>().unwrap().into()
    }

    #[test]
    fn a_proxy_is_believed_and_a_stranger_is_not() {
        for proxy in ["127.0.0.1", "::1", "::ffff:127.0.0.1", "10.1.2.3"] {
            assert_eq!(place(proxy, &["192.0.2.7"]), at("192.0.2.7"), "{proxy}");
        }
        assert_eq!(place("198.51.100.1", &["192.0.2.7"]), at("198.51.100.1"));
        assert_eq!(Proxy::default().place("10.1.2.3".parse().unwrap(), &HeaderMap::new()), at("10.1.2.3"));
    }

    #[test]
    fn of_all_that_is_said_only_what_the_proxy_saw_counts() {
        assert_eq!(place("::1", &["203.0.113.9, 192.0.2.7"]), at("192.0.2.7"));
        assert_eq!(place("::1", &["192.0.2.7", "2001:db8::1"]), at("2001:db8::9"), "a /64 is one place");
        for none in [&["unknown"][..], &["192.0.2.7,"], &[]] {
            assert_eq!(place("::1", none), at("::1"), "{none:?}");
            let headers = none.iter().map(|said| (Proxy::FOR, HeaderValue::from_static(said))).collect();
            assert_eq!(Proxy::default().reader("::1".parse().unwrap(), &headers), None, "{none:?}");
        }
    }
}
