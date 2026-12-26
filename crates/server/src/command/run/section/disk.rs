use clap::Args;
use model::Size;

/// The disk.
#[derive(Debug, Args)]
#[command(next_help_heading = "disk")]
#[group(skip)]
pub struct Disk {
    /// What is kept free for builds: while there is less, nothing more is taken from anyone.
    #[arg(id = "disk.spare", value_name = "SIZE", default_value = "1GiB")]
    pub spare: Size,
}
