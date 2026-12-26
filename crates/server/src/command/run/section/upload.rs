use clap::Args;

use crate::command::time::Time;

/// One upload.
#[derive(Debug, Args)]
#[command(next_help_heading = "upload")]
#[group(skip)]
pub struct Upload {
    /// The longest one push of git may take to come in.
    #[arg(id = "upload.push", value_name = "TIME", default_value = "1h", value_parser = Time::some)]
    pub push: Time,
    /// How long a folder edited over sftp or sshfs must be quiet before it is built.
    #[arg(id = "upload.settle", value_name = "TIME", default_value = "3s")]
    pub settle: Time,
    /// How long an upload may wait on a silent client before a newer one of the same writer takes over.
    #[arg(id = "upload.silence", value_name = "TIME", default_value = "5s", value_parser = Time::some)]
    pub silence: Time,
}
