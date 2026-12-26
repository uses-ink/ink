use std::io::BufRead as _;

use clap::Args;
use exn::ResultExt;
use model::{Batch, Size};

use super::Source;
use super::allowed::Allowed;
use crate::confine::{self, Reach, Walls};
use crate::error::Error;

/// Does the one [`Batch`] stdin has, and puts what it makes in the cache.
#[derive(Debug, Args)]
pub struct Shrink {
    /// The most memory this may take before the system stops it.
    #[arg(long, value_name = "SIZE")]
    max_memory: Size,
    /// The most memory for the pictures it has open at once.
    #[arg(long, value_name = "SIZE")]
    together: Size,
    #[command(flatten)]
    allowed: Allowed,
    #[command(flatten)]
    walls: Walls,
    #[command(flatten)]
    source: Source,
}

impl Shrink {
    /// The least a process can ask for: it runs while nobody else has a use for the processor.
    const LAST: i32 = 19;

    pub fn run(mut self) -> exn::Result<(), Error> {
        self.allowed.hold(&mut self.source);
        confine::memory(self.max_memory, self.max_memory)?;
        // Threads start as the one that starts them is. One that is confined may not ask any more.
        rustix::process::nice(Self::LAST).map_err(std::io::Error::from).or_raise(|| Error::Shrink)?;
        let root = self.source.keep.root()?;
        self.walls.enter(&Reach { read: vec![self.source.folder.clone()], write: vec![root] })?;
        super::tether();
        self.walls.crew()?;
        let mut line = String::new();
        std::io::stdin().lock().read_line(&mut line).or_raise(|| Error::Order)?;
        let batch: Batch = serde_json::from_str(&line).or_raise(|| Error::Order)?;
        let kept = self.source.keep.open()?;
        self.source.shrink(&batch, self.together, &kept)?;
        self.source.keep.swept(&kept, 0).map_or(Ok(()), Err)
    }
}
