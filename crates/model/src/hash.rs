use std::fmt;

/// The BLAKE3 hash of some bytes: what a file is, for caching and change detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hash([u8; 32]);

impl From<[u8; 32]> for Hash {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl Hash {
    /// The 32 bytes of the hash.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The hash of these bytes.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(*blake3::hash(bytes).as_bytes())
    }

    /// The hash of a value: of all that tells it apart from another of its type.
    #[must_use]
    pub fn digest(value: &impl std::hash::Hash) -> Self {
        let mut taken = Digest(blake3::Hasher::new());
        value.hash(&mut taken);
        Self(*taken.0.finalize().as_bytes())
    }

    /// The start of it, to tell the versions of one file apart in its name.
    #[must_use]
    pub fn stamp(&self) -> Stamp {
        Stamp(*self)
    }
}

/// Takes a value in, part by part.
struct Digest(blake3::Hasher);

impl std::hash::Hasher for Digest {
    fn write(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    fn finish(&self) -> u64 {
        let mut start = [0; size_of::<u64>()];
        self.0.finalize_xof().fill(&mut start);
        u64::from_le_bytes(start)
    }
}

/// The first 12 digits of a [`Hash`], as they stand in the name of a file.
#[derive(Debug, Clone, Copy)]
pub struct Stamp(Hash);

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.as_bytes().iter().take(6).try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

/// Why a text is not a [`Hash`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a hash is 64 hexadecimal digits")]
pub struct HashError;

impl std::str::FromStr for Hash {
    type Err = HashError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        blake3::Hash::from_hex(text).map(|hash| Self(*hash.as_bytes())).map_err(|_| HashError)
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&blake3::Hash::from_bytes(self.0).to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::{Hash, HashError};

    #[test]
    fn a_hash_reads_back_from_its_text() {
        let hash = Hash::of(b"ink");
        assert_eq!(hash.to_string().parse(), Ok(hash));
        assert_eq!("abc".parse::<Hash>(), Err(HashError));
        assert_eq!(hash.to_string().get(..12), Some(hash.stamp().to_string().as_str()));
    }
}
