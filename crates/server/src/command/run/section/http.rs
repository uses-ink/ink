use std::net::SocketAddr;
use std::num::NonZeroUsize;

use clap::Args;

use crate::command::time::Time;

/// Those who read sites.
#[derive(Debug, Args)]
#[command(next_help_heading = "http")]
#[group(skip)]
pub struct Http {
    /// Where to listen for http; what ends TLS stands before it.
    #[arg(id = "http.listen", value_name = "ADDRESS", default_value = "127.0.0.1:8080")]
    pub listen: SocketAddr,
    /// The most connections at once; past that, the one that stood still longest ends.
    #[arg(id = "http.connections", value_name = "COUNT", default_value = "1000")]
    pub connections: NonZeroUsize,
    /// How long a reader may take nothing of what is sent to them. What stands before the server takes up to a megabyte at
    /// a time, which a slow line needs minutes for.
    #[arg(id = "http.silence", value_name = "TIME", default_value = "15m", value_parser = Time::some)]
    pub silence: Time,
}
