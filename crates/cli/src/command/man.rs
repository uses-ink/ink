use std::io::Write as _;

use camino::Utf8PathBuf;
use clap::Args;
use exn::ResultExt;

use super::shipped;
use crate::error::Error;

#[derive(Debug, Args)]
pub struct Man {
    /// Write `ink.1` and a page for each command here, over earlier ones.
    folder: Option<Utf8PathBuf>,
}

impl Man {
    pub fn run(self) -> exn::Result<(), Error> {
        let Some(folder) = self.folder else {
            let mut out = Vec::new();
            clap_mangen::Man::new(shipped::commands()).render(&mut out).or_raise(|| Error::Reply)?;
            return std::io::stdout().lock().write_all(&out).or_raise(|| Error::Reply);
        };
        let failed = || Error::Folder { path: folder.clone() };
        std::fs::create_dir_all(&folder).or_raise(failed)?;
        clap_mangen::generate_to(shipped::commands(), &folder).or_raise(failed)
    }
}
