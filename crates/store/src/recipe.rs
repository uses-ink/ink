use std::collections::BTreeSet;

use model::Hash;

/// The crates whose code decides an object's bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Encoders {
    /// Those ink calls.
    pub crates: &'static [&'static str],
    /// The digest of their names and versions and of all they are built on, as `Cargo.lock` has them.
    /// `cargo xtask check` computes it.
    pub locked: &'static str,
}

impl Encoders {
    /// The digest of crates given by name and version, sorted.
    #[must_use]
    pub fn digest(crates: &BTreeSet<(&str, &str)>) -> String {
        let mut feed = Feed::new();
        for (name, version) in crates {
            feed.text(name).text(version);
        }
        feed.0.finalize().to_hex().chars().take(16).collect()
    }
}

/// How one kind of object is made. Every field that decides the bytes is fed to the key, so a new field is
/// one line here and an old object can never answer for a new recipe.
pub trait Recipe {
    /// The kind of object, as written into its key.
    const KIND: &'static str;
    /// Bumped by hand when ink's own code around the encoder changes the bytes.
    const FORMAT: u32;

    /// The crates whose code decides the bytes.
    fn encoders(&self) -> Encoders;

    /// Feeds every field that decides the bytes.
    fn feed(&self, feed: &mut Feed);
}

/// A key being hashed: each value is written with its length, so no two field lists hash alike.
pub struct Feed(blake3::Hasher);

/// A picture resized to `width` and encoded as AVIF.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Avif {
    /// The hash of the picture as sent.
    pub source: Hash,
    /// The width it is read at, which is less than its own for a JPEG that is read smaller.
    pub read: u32,
    /// The width in pixels.
    pub width: u32,
    /// The encoder's quality.
    pub quality: f32,
    /// The encoder's speed.
    pub speed: u8,
}

/// A picture as wide as `width`, as JPEG: for those that show a feed and know no newer kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Jpeg {
    /// The hash of the picture as sent.
    pub source: Hash,
    /// The width it is read at.
    pub read: u32,
    /// The width in pixels.
    pub width: u32,
    /// The encoder's quality, 1 to 100.
    pub quality: u8,
    /// The most bytes it may be, for which the quality is lowered.
    pub most: u32,
}

/// The mean colour of a picture: three bytes, or none when it is not opaque.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mean {
    /// The hash of the picture as sent.
    pub source: Hash,
    /// The width it is read at.
    pub read: u32,
}

/// Why a picture cannot be read, in words, for one whose header promised that it could be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unread {
    /// The hash of the picture as sent.
    pub source: Hash,
    /// The most bytes of memory it was tried in.
    pub memory: u64,
}

impl Feed {
    /// A feed under ink's store key context.
    #[must_use]
    pub fn new() -> Self {
        Self(blake3::Hasher::new_derive_key("ink store v1"))
    }

    /// Writes a text, length first.
    pub fn text(&mut self, text: &str) -> &mut Self {
        self.bytes(text.as_bytes())
    }

    /// Writes bytes, length first.
    pub fn bytes(&mut self, bytes: &[u8]) -> &mut Self {
        self.0.update(&u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes());
        self.0.update(bytes);
        self
    }

    /// Writes a number.
    pub fn number(&mut self, n: u64) -> &mut Self {
        self.0.update(&n.to_le_bytes());
        self
    }

    /// The finished hash.
    #[must_use]
    pub fn finish(&self) -> [u8; 32] {
        *self.0.finalize().as_bytes()
    }
}

impl Default for Feed {
    fn default() -> Self {
        Self::new()
    }
}

impl Avif {
    /// What decodes and resizes, and what encodes.
    pub const ENCODERS: Encoders = Encoders {
        crates: &["image", "zune-jpeg", "moxcms", "fast_image_resize", "ravif"],
        locked: "81d65b32e4cb5ab2",
    };
}

impl Recipe for Avif {
    const KIND: &'static str = "avif";
    const FORMAT: u32 = 4;

    fn encoders(&self) -> Encoders {
        Self::ENCODERS
    }

    fn feed(&self, feed: &mut Feed) {
        feed.bytes(self.source.as_bytes())
            .number(u64::from(self.read))
            .number(u64::from(self.width))
            .number(u64::from(self.quality.to_bits()))
            .number(u64::from(self.speed));
    }
}

impl Jpeg {
    /// What decodes and resizes, and what encodes.
    pub const ENCODERS: Encoders = Encoders {
        crates: &["image", "zune-jpeg", "moxcms", "fast_image_resize", "jpeg-encoder"],
        locked: "cb5efca2d78442ad",
    };
}

impl Recipe for Jpeg {
    const KIND: &'static str = "jpeg";
    const FORMAT: u32 = 1;

    fn encoders(&self) -> Encoders {
        Self::ENCODERS
    }

    fn feed(&self, feed: &mut Feed) {
        feed.bytes(self.source.as_bytes())
            .number(u64::from(self.read))
            .number(u64::from(self.width))
            .number(u64::from(self.quality))
            .number(u64::from(self.most));
    }
}

impl Mean {
    /// What decodes.
    pub const ENCODERS: Encoders = Encoders { crates: &["image", "zune-jpeg", "moxcms"], locked: "576b9388c144f8c6" };
}

impl Recipe for Mean {
    const KIND: &'static str = "mean";
    const FORMAT: u32 = 3;

    fn encoders(&self) -> Encoders {
        Self::ENCODERS
    }

    fn feed(&self, feed: &mut Feed) {
        feed.bytes(self.source.as_bytes()).number(u64::from(self.read));
    }
}

impl Recipe for Unread {
    const KIND: &'static str = "unread";
    const FORMAT: u32 = 2;

    fn encoders(&self) -> Encoders {
        Mean::ENCODERS
    }

    fn feed(&self, feed: &mut Feed) {
        feed.bytes(self.source.as_bytes()).number(self.memory);
    }
}
