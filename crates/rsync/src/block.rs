use tokio::io::{AsyncRead, AsyncWrite};

use crate::error::{Error, Result};
use crate::wire::{Reader, Writer};

/// How the file here is cut into blocks, of which the client then names those it need not send.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Blocks {
    /// How many there are.
    pub count: u32,
    /// How many bytes each has.
    pub length: u32,
    /// How many bytes are kept of each one's sum.
    pub sum: u32,
    /// How many bytes the last has, when it is shorter.
    pub rest: u32,
}

impl Blocks {
    /// The least and the most bytes of a block. Above the most, versions before 31 disagree on compressed data.
    const LEAST: u64 = 700;
    const MOST: u64 = 0xfff8;

    /// How to cut a file of so many bytes. Blocks are about as long as there are many, and of each sum so much is
    /// kept that two blocks of one file rarely share it; `full` keeps all `sum` bytes.
    pub fn of(bytes: u64, sum: usize, full: bool) -> Option<Self> {
        let length = (bytes.isqrt() & !7).clamp(Self::LEAST, Self::MOST);
        let kept = if full {
            sum
        } else {
            let bits = 10 + 2 * u64::from(bytes.checked_ilog2()?) - u64::from(length.ilog2());
            let more = usize::try_from(bits.saturating_sub(24) / 8).ok()?;
            more.clamp(2, sum)
        };
        Some(Self {
            count: u32::try_from(bytes.div_ceil(length)).ok()?,
            length: u32::try_from(length).ok()?,
            sum: u32::try_from(kept).ok()?,
            rest: u32::try_from(bytes % length).ok()?,
        })
    }

    /// Where the block at `at` starts and how long it is; `None` when there is none.
    pub fn at(&self, at: u32) -> Option<(u64, usize)> {
        let last = at.checked_add(1)? == self.count;
        let length = if last && self.rest != 0 { self.rest } else { self.length };
        (at < self.count).then_some((u64::from(at) * u64::from(self.length), length as usize))
    }

    pub async fn write<W: AsyncWrite + Unpin>(&self, to: &mut Writer<W>) -> Result<()> {
        for number in [self.count, self.length, self.sum, self.rest] {
            to.int(number.cast_signed()).await?;
        }
        Ok(())
    }

    /// Reads the blocks a client goes by, which are those it was told.
    pub async fn read<R: AsyncRead + Unpin>(from: &mut Reader<R>) -> Result<Self> {
        let mut numbers = [0; 4];
        for number in &mut numbers {
            *number = u32::try_from(from.int().await?).map_err(|_| Error::Strange("a block that is no block"))?;
        }
        let [count, length, sum, rest] = numbers;
        Ok(Self { count, length, sum, rest })
    }
}

#[cfg(test)]
mod tests {
    use super::Blocks;

    #[test]
    fn blocks_are_as_long_as_rsync_makes_them() {
        let of = |bytes| Blocks::of(bytes, 16, false).unwrap();
        assert_eq!(of(1), Blocks { count: 1, length: 700, sum: 2, rest: 1 });
        assert_eq!(of(1400), Blocks { count: 2, length: 700, sum: 2, rest: 0 });
        assert_eq!(of(1_000_000), Blocks { count: 1000, length: 1000, sum: 2, rest: 0 });
        assert_eq!(of(50 << 20), Blocks { count: 7242, length: 7240, sum: 3, rest: 3960 });
        assert_eq!(Blocks::of(1400, 8, true).unwrap().sum, 8);
        assert_eq!((of(1401).at(2), of(1401).at(3), of(1400).at(1)), (Some((1400, 1)), None, Some((700, 700))));
    }
}
