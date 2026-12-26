//! The networks this computer is in that a preview may be shared on, and which of them `--lan` means.

use std::fmt;
use std::net::{AddrParseError, Ipv4Addr};
use std::str::FromStr;

use exn::{OptionExt as _, ResultExt as _};
use if_addrs::IfAddr;

use crate::error::Error;

/// What `--lan` says of the address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// Nothing: there is one to find.
    Found,
    /// This one.
    At(Ipv4Addr),
}

impl FromStr for Wanted {
    type Err = AddrParseError;

    /// Nothing written is how clap says the flag had no value.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() { Ok(Self::Found) } else { text.parse().map(Self::At) }
    }
}

/// One network, as this computer is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Network {
    /// The name of its interface, by which a VPN is told from the wifi.
    pub name: String,
    /// The address this computer has there.
    pub ip: Ipv4Addr,
}

impl fmt::Display for Network {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} on {}", self.ip, self.name)
    }
}

impl Network {
    /// Those of the interfaces that are up and have something on the other end.
    pub fn all() -> exn::Result<Vec<Self>, Error> {
        let found = if_addrs::get_if_addrs().or_raise(|| Error::Lan)?;
        let up = found.into_iter().filter(|found| found.is_oper_up() && !found.is_loopback());
        Ok(up
            .filter_map(|found| match found.addr {
                IfAddr::V4(address) => Some(Self { name: found.name, ip: address.ip }),
                IfAddr::V6(_) => None,
            })
            .collect())
    }

    /// Whether only neighbours reach it. The preview goes unencrypted, so any other address is refused.
    fn near(ip: Ipv4Addr) -> bool {
        ip.is_private() || ip.is_link_local()
    }

    /// The one of `all` that is wanted. None is picked among several.
    pub fn choose(wanted: Wanted, all: Vec<Self>) -> exn::Result<Self, Error> {
        match wanted {
            Wanted::At(address) if address.is_loopback() => exn::bail!(Error::Loopback { address }),
            Wanted::At(address) if !Self::near(address) => exn::bail!(Error::Public { address }),
            Wanted::At(address) => {
                all.into_iter().find(|network| network.ip == address).ok_or_raise(|| Error::Absent { address })
            }
            Wanted::Found => {
                let near: Vec<Self> = all.into_iter().filter(|network| Self::near(network.ip)).collect();
                match near.as_slice() {
                    [] => exn::bail!(Error::Lan),
                    [one] => Ok(one.clone()),
                    [one, ..] => {
                        let found: Vec<String> = near.iter().map(ToString::to_string).collect();
                        exn::bail!(Error::Several { found: found.join(", "), one: one.ip })
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use model::Coded as _;

    use super::Network;
    use crate::error::Error;

    fn choose(wanted: &str, all: &[(&str, &str)]) -> Result<String, Error> {
        let all = all.iter().map(|(name, ip)| Network { name: (*name).to_owned(), ip: ip.parse().unwrap() });
        let chosen = Network::choose(wanted.parse().unwrap(), all.collect());
        chosen.map(|network| network.to_string()).map_err(|failure| (*failure).clone())
    }

    #[test]
    fn a_preview_is_shared_among_neighbours_alone() {
        for ip in ["192.168.1.5", "10.1.2.3", "172.16.0.4", "169.254.7.7"] {
            assert_eq!(choose("", &[("eth0", ip)]).unwrap(), format!("{ip} on eth0"));
        }
        for ip in ["8.8.4.4", "203.0.113.9", "51.15.1.1", "100.64.3.4", "172.32.0.1", "0.0.0.0"] {
            assert_eq!(choose("", &[("eth0", ip)]), Err(Error::Lan), "{ip}");
            let address = ip.parse().unwrap();
            assert_eq!(choose(ip, &[("eth0", ip)]), Err(Error::Public { address }), "{ip}");
        }
        assert_eq!(choose("", &[]), Err(Error::Lan));
        let address = "127.0.0.1".parse().unwrap();
        assert_eq!(choose("127.0.0.1", &[]), Err(Error::Loopback { address }));
    }

    #[test]
    fn of_several_none_is_picked_and_each_is_named_with_its_interface() {
        let all = [("wlan0", "192.168.1.5"), ("tun0", "10.8.0.2"), ("wan", "8.8.4.4")];
        let one = "192.168.1.5".parse().unwrap();
        let found = "192.168.1.5 on wlan0, 10.8.0.2 on tun0".to_owned();
        assert_eq!(choose("", &all), Err(Error::Several { found: found.clone(), one }));
        // Added to what was typed: the folder and the port stay.
        let help = Error::Several { found, one }.help();
        assert!(help.ends_with("to --lan, like --lan=192.168.1.5") && !help.contains("ink serve"), "{help}");
        assert_eq!(choose("10.8.0.2", &all).unwrap(), "10.8.0.2 on tun0");
        let address = "10.9.9.9".parse().unwrap();
        assert_eq!(choose("10.9.9.9", &all), Err(Error::Absent { address }));
    }
}
