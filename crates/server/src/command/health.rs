use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use clap::Args;
use exn::ResultExt;
use ink_server::{Error, Web};
use ureq::Agent;

use super::Command;
use super::run::section::Http;

/// What asks: a container's check, or a host.
#[derive(Debug, Args)]
pub struct Health {
    #[command(flatten)]
    http: Http,
}

impl Health {
    /// The longest the server has to answer.
    const PATIENCE: Duration = Duration::from_secs(5);

    pub fn run(self) -> exn::Result<(), Error> {
        let address = Self::here(self.http.listen);
        let agent: Agent = Agent::config_builder().timeout_global(Some(Self::PATIENCE)).proxy(None).build().into();
        let unwell = || Error::Unwell { address };
        let mut asked = agent.get(format!("http://{address}{}", Web::HEALTH)).call().or_raise(unwell)?;
        let says = asked.body_mut().read_to_string().or_raise(unwell)?;
        Command::say(format_args!("{says}"))
    }

    /// Where one that listens there is reached from this machine.
    pub fn here(listen: SocketAddr) -> SocketAddr {
        let ip = match listen.ip() {
            IpAddr::V4(ip) if ip.is_unspecified() => Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(ip) if ip.is_unspecified() => Ipv6Addr::LOCALHOST.into(),
            ip => ip,
        };
        SocketAddr::new(ip, listen.port())
    }
}
