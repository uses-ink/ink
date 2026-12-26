use std::io::BufWriter;

use camino::Utf8PathBuf;
use clap::Args;
use exn::ResultExt;
use gix_hash::ObjectId;
use model::Size;

use crate::confine::{self, Reach, Walls};
use crate::error::Error;

/// Reads a pack from stdin, and says on stdout what the commit it brings holds.
#[derive(Debug, Args)]
pub struct Unpack {
    /// The objects that are there already.
    objects: Utf8PathBuf,
    /// Where the pack goes.
    incoming: Utf8PathBuf,
    /// The commit that is pushed.
    #[arg(long, value_name = "HASH")]
    tip: ObjectId,
    /// The commit the folder holds now.
    #[arg(long, value_name = "HASH")]
    old: Option<ObjectId>,
    /// The most files and folders it may hold.
    #[arg(long, value_name = "COUNT")]
    max_files: usize,
    /// The most bytes of a file that is kept.
    #[arg(long, value_name = "SIZE")]
    max_file_bytes: Size,
    /// The most memory this may take before the system stops it.
    #[arg(long, value_name = "SIZE")]
    max_memory: Size,
    #[command(flatten)]
    walls: Walls,
}

impl Unpack {
    pub fn run(self) -> exn::Result<(), Error> {
        confine::memory(self.max_memory, self.max_memory)?;
        self.walls.enter(&Reach { read: vec![self.objects.clone()], write: vec![self.incoming.clone()] })?;
        self.walls.alone()?;
        let unpack = git::Unpack {
            objects: self.objects,
            incoming: self.incoming,
            tip: self.tip,
            old: self.old,
            files: self.max_files,
            file_bytes: self.max_file_bytes.0,
        };
        let (mut from, mut to) = (std::io::stdin().lock(), BufWriter::new(std::io::stdout()));
        unpack.run(&mut from, &mut to).or_raise(|| Error::Unpack)
    }
}
