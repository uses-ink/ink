use std::net::SocketAddr;
use std::num::{NonZeroU16, NonZeroUsize};

use clap::Args;

use crate::command::rate::Rate;
use crate::command::time::Time;

/// Connections over ssh.
#[derive(Debug, Args)]
#[command(next_help_heading = "ssh")]
#[group(skip)]
pub struct Ssh {
    /// Where to listen for ssh.
    #[arg(id = "ssh.listen", value_name = "ADDRESS", default_value = "0.0.0.0:2222")]
    pub listen: SocketAddr,
    /// The port writers type, when it is not the one listened on.
    #[arg(id = "ssh.port", value_name = "PORT")]
    pub port: Option<NonZeroU16>,
    /// The most connections at once.
    #[arg(id = "ssh.connections", value_name = "COUNT", default_value = "200")]
    pub connections: NonZeroUsize,
    /// How long someone has to show their key.
    #[arg(id = "ssh.greeting", value_name = "TIME", default_value = "30s", value_parser = Time::some)]
    pub greeting: Time,
    /// How long a connection may say nothing.
    #[arg(id = "ssh.idle", value_name = "TIME", default_value = "10m", value_parser = Time::some)]
    pub idle: Time,
    #[command(flatten)]
    pub address: Address,
}

/// Those from one address.
#[derive(Debug, Args)]
#[command(next_help_heading = "ssh.address")]
#[group(skip)]
pub struct Address {
    /// The most connections at once from one address.
    #[arg(id = "ssh.address.connections", value_name = "COUNT", default_value = "20")]
    pub connections: NonZeroUsize,
    /// How often connections may come from one address.
    #[arg(id = "ssh.address.arrivals", value_name = "RATE", default_value = "120/m")]
    pub arrivals: Rate,
}
