use clap::{ArgAction, Args};
use model::Address;

/// Whose a name is.
#[derive(Debug, Args)]
#[command(next_help_heading = "github")]
#[group(skip)]
pub struct Github {
    /// Whether to ask GitHub whose a name is; if not, every free name goes to whoever is first.
    #[arg(id = "github.ask", value_name = "BOOL", default_value_t = true, action = ArgAction::Set)]
    pub ask: bool,
    /// Where to ask.
    #[arg(id = "github.url", value_name = "URL", default_value = "https://github.com")]
    pub url: Address,
}
