use std::num::NonZeroUsize;

use clap::Args;

use crate::command::rate::Rate;
use crate::command::time::Time;

/// Those who run `ssh join@` to sign up.
#[derive(Debug, Args)]
#[command(next_help_heading = "join")]
#[group(skip)]
pub struct Join {
    /// The most people signing up at once.
    #[arg(id = "join.connections", value_name = "COUNT", default_value_t = 50)]
    pub connections: usize,
    /// How long someone new has to sign up.
    #[arg(id = "join.time", value_name = "TIME", default_value = "10m", value_parser = Time::some)]
    pub time: Time,
    /// The most names that come by one invite of yours, with everyone who is then invited by those.
    #[arg(id = "join.names", value_name = "COUNT", default_value = "10")]
    pub names: NonZeroUsize,
    #[command(flatten)]
    pub address: Address,
}

/// Those from one address.
#[derive(Debug, Args)]
#[command(next_help_heading = "join.address")]
#[group(skip)]
pub struct Address {
    /// The most people signing up at once from one address.
    #[arg(id = "join.address.connections", value_name = "COUNT", default_value_t = 5)]
    pub connections: usize,
    /// How often names and invites may be tried from one address.
    #[arg(id = "join.address.tries", value_name = "RATE", default_value = "20/m")]
    pub tries: Rate,
}
