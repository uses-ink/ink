use std::io::BufRead as _;

use clap::Args;
use disk::Folder;
use exn::ResultExt;
use model::{Batch, Card, Size};
use site::{Cards, Scan};
use store::{Disk, Shelf};

use super::allowed::Allowed;
use crate::command::source::Source;
use crate::confine::{Reach, Walls};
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
        super::memory(self.max_memory, self.max_memory)?;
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

impl Source {
    /// Has what waits for some of the folder's files put into the cache, or one noted as impossible: at most `together` bytes
    /// of pictures at once.
    fn shrink(&self, batch: &Batch, together: Size, kept: &Shelf<Disk>) -> exn::Result<(), Error> {
        let shrink = site::Shrink { together: together.0, ..self.shrink.clone() };
        let wants = match batch {
            Batch::Make(wants) => wants.as_slice(),
            Batch::Refuse(want) => std::slice::from_ref(want),
        };
        let cards: Vec<Card> = wants.iter().filter_map(|want| want.card.clone()).collect();
        let files = wants.iter().filter(|want| want.card.is_none()).map(|want| &want.file);
        let tree = Folder::new(&self.folder).some(files, Scan::new(self.limits)).or_raise(|| Error::Shrink)?;
        let pictures: Vec<_> = tree.iter().map(|(_, blob)| blob.clone()).collect();
        let fed = wants.iter().filter(|want| want.mailed).filter_map(|want| tree.get(&want.file));
        let fed: Vec<_> = fed.cloned().collect();
        match batch {
            Batch::Make(_) => {
                Cards::make(&cards, kept);
                shrink.make(&pictures, kept);
                shrink.mail(&fed, kept);
            }
            Batch::Refuse(_) => {
                for card in &cards {
                    Cards::refuse(card, kept);
                }
                for picture in &pictures {
                    shrink.refuse(picture, kept);
                }
            }
        }
        Ok(())
    }
}
