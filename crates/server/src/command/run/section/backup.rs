use camino::Utf8PathBuf;
use clap::Args;

use crate::command::Root;
use crate::command::time::Time;

/// What the server is told of its backups, which something else makes.
#[derive(Debug, Args)]
#[command(next_help_heading = "backup")]
#[group(skip)]
pub struct Backup {
    /// A file that whatever backs up this server touches when it has done so.
    #[arg(id = "backup.mark", value_name = "FILE", default_value = "/var/cache/ink-backup/done", value_parser = Root::path())]
    pub mark: Utf8PathBuf,
    /// How old the last backup may be before `check` and `status` say it is old.
    #[arg(id = "backup.age", value_name = "TIME", default_value = "48h", value_parser = Time::some)]
    pub age: Time,
}
