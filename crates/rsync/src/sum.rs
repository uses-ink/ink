use md4::Md4;
use md5::{Digest as _, Md5};
use xxhash_rust::xxh64::{Xxh64, xxh64};

/// How bytes are summed up, to see whether both sides have the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum Sum {
    Xxh64,
    Md5,
    Md4,
    /// What every rsync used before protocol 30, which seeds the sum of a whole file too. No one can ask for it.
    #[strum(disabled)]
    Old,
}

/// The sum of a file so far.
pub enum Summing {
    Xxh64(Xxh64),
    Md5(Md5),
    Md4(Md4),
}

impl Sum {
    /// Those a client may pick from, the best first.
    pub const OFFERED: [Self; 3] = [Self::Xxh64, Self::Md5, Self::Md4];

    /// How many bytes a sum has.
    pub fn length(self) -> usize {
        if self == Self::Xxh64 { 8 } else { 16 }
    }

    /// The sum of one block. `first` says whether the seed goes before the bytes, which MD5 had wrong once.
    pub fn block(self, bytes: &[u8], seed: i32, first: bool) -> Vec<u8> {
        let salt = seed.to_le_bytes();
        match self {
            Self::Xxh64 => xxh64(bytes, i64::from(seed).cast_unsigned()).to_le_bytes().to_vec(),
            Self::Md5 if first => Md5::new().chain_update(salt).chain_update(bytes).finalize().to_vec(),
            Self::Md5 => Md5::new().chain_update(bytes).chain_update(salt).finalize().to_vec(),
            Self::Md4 | Self::Old => Md4::new().chain_update(bytes).chain_update(salt).finalize().to_vec(),
        }
    }

    /// The bytes of the weak sum of a block, which a client rolls along its file to find the block in it.
    pub fn weak(bytes: &[u8]) -> [u8; 4] {
        let (mut plain, mut summed) = (0_u32, 0_u32);
        for byte in bytes {
            // rsync adds them as signed.
            plain = plain.wrapping_add_signed(byte.cast_signed().into());
            summed = summed.wrapping_add(plain);
        }
        ((plain & 0xffff).wrapping_add(summed << 16)).to_le_bytes()
    }

    /// Starts the sum of a whole file as it is sent.
    pub fn sent(self, seed: i32) -> Summing {
        let mut summing = self.whole();
        if self == Self::Old {
            summing.add(&seed.to_le_bytes());
        }
        summing
    }

    /// Starts the sum of a whole file as `--checksum` lists it.
    pub fn whole(self) -> Summing {
        match self {
            Self::Xxh64 => Summing::Xxh64(Xxh64::new(0)),
            Self::Md5 => Summing::Md5(Md5::new()),
            Self::Md4 | Self::Old => Summing::Md4(Md4::new()),
        }
    }
}

impl Summing {
    pub fn add(&mut self, bytes: &[u8]) {
        match self {
            Self::Xxh64(sum) => sum.update(bytes),
            Self::Md5(sum) => sum.update(bytes),
            Self::Md4(sum) => sum.update(bytes),
        }
    }

    pub fn end(self) -> Vec<u8> {
        match self {
            Self::Xxh64(sum) => sum.digest().to_le_bytes().to_vec(),
            Self::Md5(sum) => sum.finalize().to_vec(),
            Self::Md4(sum) => sum.finalize().to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use md5::{Digest as _, Md5};

    use super::Sum;

    #[test]
    fn the_seed_of_a_block_goes_where_each_way_of_summing_has_it() {
        let (seed, salted) = (0x0102_0304_i32, |parts: [&[u8]; 2]| Md5::digest(parts.concat()).to_vec());
        let salt = seed.to_le_bytes();
        assert_eq!(Sum::Md5.block(b"block", seed, true), salted([&salt, b"block"]));
        assert_eq!(Sum::Md5.block(b"block", seed, false), salted([b"block", &salt]), "as before it was put right");
    }
}
