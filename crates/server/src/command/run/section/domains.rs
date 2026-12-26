use std::net::SocketAddr;
use std::num::NonZeroUsize;

use clap::{ArgAction, Args};
use url::Url;

use crate::command::time::Time;

/// Domains of writers' own.
#[derive(Debug, Args)]
#[command(next_help_heading = "domains")]
#[group(skip)]
pub struct Domains {
    /// Turns them on: where Caddy asks before it gets a certificate, an address of this machine alone.
    #[arg(id = "domains.listen", value_name = "ADDRESS")]
    pub listen: Option<SocketAddr>,
    /// Takes bare names (`example.com`) too. Turning it on promises writers that this machine keeps its addresses, for
    /// their DNS may hold them as numbers. Switched off, no bare name is served from the next start.
    #[arg(id = "domains.bare", value_name = "BOOL", default_value_t = false, action = ArgAction::Set)]
    pub bare: bool,
    /// The account certificates are made under, for the CAA record to name.
    #[arg(id = "domains.account", value_name = "URL")]
    pub account: Option<Url>,
    /// The name the certificate authority answers to in a CAA record.
    #[arg(id = "domains.issuer", value_name = "DOMAIN", default_value = "letsencrypt.org")]
    pub issuer: String,
    /// The most domains served in all, each of which has a certificate.
    #[arg(id = "domains.most", value_name = "COUNT", default_value = "100")]
    pub most: NonZeroUsize,
    /// The most new domains one writer may have served in a week.
    #[arg(id = "domains.weekly", value_name = "COUNT", default_value = "5")]
    pub weekly: NonZeroUsize,
    /// How often each domain is looked at.
    #[arg(id = "domains.every", value_name = "TIME", default_value = "10m", value_parser = Time::some)]
    pub every: Time,
    /// How long a domain may be wrong before it is served no more.
    #[arg(id = "domains.patience", value_name = "TIME", default_value = "3h", value_parser = Time::some)]
    pub patience: Time,
    /// How long a domain that is not served is kept for its writer.
    #[arg(id = "domains.grace", value_name = "TIME", default_value = "720h", value_parser = Time::some)]
    pub grace: Time,
}
