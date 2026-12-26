use clap::Args;

use crate::command::time::Time;

/// Those who search sites.
#[derive(Debug, Args)]
#[command(next_help_heading = "search")]
#[group(skip)]
pub struct Search {
    /// The most of one core all searches take together, in percent; 0 for sites that are not searched.
    #[arg(id = "search.share", value_name = "PERCENT", default_value = "20", value_parser = clap::value_parser!(u32).range(..=100))]
    pub share: u32,
    /// How long someone waits for their turn before they are told to try again.
    #[arg(id = "search.wait", value_name = "TIME", default_value = "5s", value_parser = Time::some)]
    pub wait: Time,
}
