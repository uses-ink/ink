use strum::VariantArray;

use crate::{Media, Path};

/// A compression browsers read. A sink may keep a copy of a file in each beside it: `index.html.br`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, VariantArray, strum::Display, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum Codec {
    /// Brotli, `.br`.
    Brotli,
    /// Gzip, `.gz`.
    Gzip,
}

impl Codec {
    /// The compressions worth keeping a copy in for this kind of file: all for text, none for what is
    /// compressed already.
    #[must_use]
    pub fn of(media: Media) -> &'static [Self] {
        if media.compresses() { Self::VARIANTS } else { &[] }
    }

    /// The file extension of its copies.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Brotli => "br",
            Self::Gzip => "gz",
        }
    }

    /// Its name in HTTP headers.
    #[must_use]
    pub const fn coding(self) -> &'static str {
        match self {
            Self::Brotli => "br",
            Self::Gzip => "gzip",
        }
    }

    /// The one of this name in HTTP headers, in any case.
    #[must_use]
    pub fn coded(name: &str) -> Option<Self> {
        Self::VARIANTS.iter().copied().find(|codec| codec.coding().eq_ignore_ascii_case(name))
    }

    /// Where the copy of `file` is.
    #[must_use]
    pub fn copy(self, file: &Path) -> Path {
        Path::made(format_args!("{file}.{}", self.extension()))
    }
}

#[cfg(test)]
mod tests {
    use strum::VariantArray;

    use super::Codec;

    #[test]
    fn a_copy_is_beside_its_file_and_a_coding_reads_back() {
        let file = "a/index.html".parse().unwrap();
        let copies: Vec<_> = Codec::VARIANTS.iter().map(|codec| codec.copy(&file).to_string()).collect();
        assert_eq!(copies, ["a/index.html.br", "a/index.html.gz"]);
        assert!(Codec::VARIANTS.iter().all(|codec| Codec::coded(codec.coding()) == Some(*codec)));
        assert_eq!((Codec::coded("GZIP"), Codec::coded("identity")), (Some(Codec::Gzip), None));
    }
}
