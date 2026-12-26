use std::net::{IpAddr, SocketAddr};
use std::num::NonZeroUsize;
use std::time::Duration;

use clap::Args;
use ink_server::Hall;
use ipnet::{AddrParseError, IpNet};

use crate::command::time::Time;

/// Those who read sites.
#[derive(Debug, Args)]
#[command(next_help_heading = "http")]
#[group(skip)]
pub struct Http {
    /// Where to listen for http; what ends TLS stands before it.
    #[arg(id = "http.listen", value_name = "ADDRESS", default_value = "127.0.0.1:8080")]
    pub listen: SocketAddr,
    /// The most readers answered at once; past that, one goes from where most of them are.
    #[arg(id = "http.connections", value_name = "COUNT", default_value = "1000")]
    pub connections: NonZeroUsize,
    /// How long a reader may take nothing of what is sent to them. What stands before the server takes up to a megabyte at
    /// a time, which a slow line needs minutes for.
    #[arg(id = "http.silence", value_name = "TIME", default_value = "15m", value_parser = Time::some)]
    pub silence: Time,
    /// Where the program that ends TLS connects from, when it is not on this machine: an address, or a network. Only what
    /// comes from there is believed when it says who reads.
    #[arg(id = "http.proxy", value_name = "NETWORK", value_parser = Http::network)]
    pub proxy: Option<IpNet>,
}

impl Http {
    /// A network, or an address alone.
    fn network(text: &str) -> Result<IpNet, AddrParseError> {
        text.parse().or_else(|error| text.parse::<IpAddr>().map(IpNet::from).map_err(|_| error))
    }

    /// How readers are let in, with so long to finish what is under way when the server stops.
    pub const fn hall(&self, parting: Duration) -> Hall {
        Hall { connections: self.connections.get(), silence: self.silence.0, proxy: self.proxy, parting }
    }
}
