//! The size of ink's own hosting: what `ink` holds a folder to, and what a server starts with.

use std::num::{NonZeroU32, NonZeroUsize};

use super::{Limits, Shrink};

impl Limits {
    /// What one writer of a server may have, until its host says otherwise.
    pub const HOSTED: Self = Self {
        files: 10_000,
        file_bytes: 50 << 20,
        total_bytes: 250 << 20,
        folders: 16,
        depth: 32,
        front: 64 << 10,
        code: 256 << 10,
        math: 256 << 10,
        text: 2 << 20,
        notes: 20,
        list: NonZeroUsize::MIN.saturating_add(199),
        output: 500 << 20,
        search: 32 << 20,
    };
}

impl Shrink {
    /// What a server leaves one picture of the gibibyte a build has where there is enough: less the program, a thread
    /// and the largest file.
    const PICTURE: u64 = (1 << 30) - (84 << 20);

    /// How a server shrinks pictures, until its host says otherwise.
    #[must_use]
    pub fn hosted() -> Self {
        Self {
            widths: [640, 1280].into_iter().filter_map(NonZeroU32::new).collect(),
            quality: 70.0,
            speed: 6,
            pixels: 50_000_000,
            memory: Self::PICTURE,
            together: Self::PICTURE,
            later: false,
        }
    }
}
