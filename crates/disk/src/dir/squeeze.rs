use std::io::{Error, Result, Write as _};

use mbrotli::{Compressor, EncoderConfig, Quality};
use model::{Codec, Hash};
use store::Encoders;

/// How hard to compress the copies; the host picks, a local preview cheaper than a published site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Squeeze {
    /// Brotli quality, 0 to 11.
    pub brotli: u8,
    /// Gzip level, 0 to 9.
    pub gzip: u32,
}

/// Where trying harder stops to pay: a page is 1511 bytes at brotli's 6 and 1502 at 9, for twice the time. The two
/// qualities above that make it 100 smaller, and take twenty times as long.
impl Default for Squeeze {
    fn default() -> Self {
        Self { brotli: 6, gzip: 6 }
    }
}

impl Squeeze {
    /// What compresses.
    pub const ENCODERS: Encoders = Encoders { crates: &["mbrotli", "flate2"], locked: "022ed2647374583c" };

    /// Bumped by hand when ink's own code around them changes the bytes.
    const FORMAT: u32 = 2;

    /// The hash of all that decides what a copy of a file is.
    pub(crate) fn digest(self) -> Hash {
        Hash::digest(&(self, Self::FORMAT, Self::ENCODERS.locked))
    }

    /// What makes copies of files, one after the other.
    pub(crate) fn ready(self) -> Squeezer {
        Squeezer { squeeze: self, brotli: None }
    }
}

/// Makes compressed copies, and holds on to the room it took for one to make the next in.
pub(crate) struct Squeezer {
    squeeze: Squeeze,
    brotli: Option<Compressor>,
}

impl Squeezer {
    pub(crate) fn copy(&mut self, codec: Codec, bytes: &[u8]) -> Result<Vec<u8>> {
        match codec {
            Codec::Brotli => {
                let mut brotli = if let Some(brotli) = self.brotli.take() {
                    brotli
                } else {
                    let quality = Quality::try_from(self.squeeze.brotli).map_err(Error::other)?;
                    Compressor::new(EncoderConfig::default().with_quality(quality)).map_err(Error::other)?
                };
                // One that failed is not used again.
                let copy = brotli.compress(bytes).map_err(Error::other)?;
                self.brotli = Some(brotli);
                Ok(copy)
            }
            Codec::Gzip => {
                let mut writer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(self.squeeze.gzip));
                writer.write_all(bytes)?;
                writer.finish()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use model::Codec;

    use super::Squeeze;

    #[test]
    fn what_was_compressed_before_changes_no_copy() {
        let page =
            |n: u32| (0..400).flat_map(|word| format!("<p>{}</p>", word * n % 97).into_bytes()).collect::<Vec<_>>();
        let mut lasting = Squeeze::default().ready();
        for n in 1..9 {
            for codec in [Codec::Brotli, Codec::Gzip] {
                let fresh = Squeeze::default().ready().copy(codec, &page(n)).unwrap();
                assert_eq!(lasting.copy(codec, &page(n)).unwrap(), fresh);
            }
        }
    }
}
