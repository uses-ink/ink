use std::io::Read as _;
use std::time::UNIX_EPOCH;

use disk::Found;
use model::Path;

use super::Run;
use crate::block::Blocks;
use crate::list::Entry;
use crate::sum::Sum;
use crate::terms::Able;

/// What is here of the files a client has.
impl Run<'_> {
    /// How much of a file is read at once.
    const PIECE: usize = 64 << 10;

    /// Whether what is here is what the client has, as far as it asks to look.
    pub fn same(&self, found: Found, entry: &Entry, path: &Path) -> bool {
        let order = self.order;
        if found.bytes != entry.bytes {
            return false;
        }
        if order.fields.sums {
            return self.sum(path).is_some_and(|sum| sum == entry.sum);
        }
        // Not all systems keep more than the seconds.
        let theirs = entry.changed.duration_since(UNIX_EPOCH).ok().map(|since| since.as_secs());
        let apart = Self::seconds(found).zip(theirs).map(|(ours, theirs)| ours.abs_diff(theirs));
        order.skip.sized || !order.skip.never && apart.is_some_and(|apart| apart <= order.skip.window)
    }

    /// The sum of a whole file here; one that cannot be read is asked for.
    fn sum(&self, path: &Path) -> Option<Vec<u8>> {
        let mut file = self.inbox.read(path).ok()?;
        let (mut sum, mut piece) = (self.terms.sum.whole(), vec![0; Self::PIECE]);
        loop {
            match file.read(&mut piece).ok()? {
                0 => return Some(sum.end()),
                read => sum.add(piece.get(..read)?),
            }
        }
    }

    /// The blocks of the file here and their sums; `None` when there are none, and all of it is to be sent.
    pub fn sums(&self, path: &Path, full: bool) -> Option<(Blocks, Vec<u8>)> {
        let terms = self.terms;
        let mut file = self.inbox.read(path).ok()?;
        let blocks =
            Blocks::of(file.metadata().ok()?.len(), terms.sum.length(), full).filter(|blocks| blocks.count > 0)?;
        let (mut sums, mut block) = (Vec::new(), Vec::new());
        for at in 0..blocks.count {
            block.resize(blocks.at(at)?.1, 0);
            file.read_exact(&mut block).ok()?;
            sums.extend(Sum::weak(&block));
            let strong = terms.sum.block(&block, terms.seed, terms.able.contains(Able::SEEDS));
            sums.extend(strong.get(..blocks.sum as usize)?);
        }
        Some((blocks, sums))
    }

    /// The second a file here last changed.
    fn seconds(found: Found) -> Option<u64> {
        Some(found.changed?.duration_since(UNIX_EPOCH).ok()?.as_secs())
    }

    /// Whether the file here changed after the one the client has.
    pub fn newer(found: Found, entry: &Entry) -> bool {
        !found.folder && found.changed.is_some_and(|changed| changed > entry.changed)
    }
}
