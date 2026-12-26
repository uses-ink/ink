use clap::Args;
use home::Here;
use ink_server::Error;

use super::Root;

#[derive(Debug, Args)]
pub struct Furnish {
    /// The server it is for.
    #[arg(long, value_name = "JSON", value_parser = |text: &str| serde_json::from_str::<Here>(text))]
    here: Here,
}

impl Furnish {
    pub fn run(self, root: &Root) -> exn::Result<(), Error> {
        root.layout().furnish(&self.here)
    }
}
