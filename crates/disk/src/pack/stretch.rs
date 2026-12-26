use std::fs::File;
use std::io::{ErrorKind, Result};
use std::os::unix::fs::FileExt as _;
use std::sync::Arc;

use super::Span;

/// A file of a site being read, a piece at a time: all of it is there until the last who reads it is done, whatever becomes
/// of the site.
#[derive(Debug)]
pub struct Stretch {
    pack: Arc<File>,
    left: Span,
}

impl Stretch {
    pub(super) fn new(pack: &Arc<File>, whole: Span) -> Self {
        Self { pack: Arc::clone(pack), left: whole }
    }

    /// How many bytes are left of it.
    #[must_use]
    pub fn left(&self) -> u64 {
        self.left.len
    }

    /// The next bytes of it, `most` at once; none at its end.
    ///
    /// # Errors
    /// When they cannot be read, or are not there.
    pub fn next(&mut self, most: usize) -> Result<Vec<u8>> {
        let mut piece = vec![0; usize::try_from(self.left.len).unwrap_or(usize::MAX).min(most)];
        self.pack.read_exact_at(&mut piece, self.left.at)?;
        let read = u64::try_from(piece.len()).map_err(|_| ErrorKind::InvalidInput)?;
        self.left = Span { at: self.left.at.saturating_add(read), len: self.left.len.saturating_sub(read) };
        Ok(piece)
    }
}
