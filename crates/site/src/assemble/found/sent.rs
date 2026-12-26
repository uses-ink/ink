use model::{Media, Path};

use crate::scan::Blob;

/// A picture or another file as it was sent.
#[derive(Debug, Clone, Copy)]
pub struct Sent<'a> {
    /// The file.
    pub path: &'a Path,
    /// What its name says it is.
    pub media: Media,
    /// What it holds.
    pub blob: &'a Blob,
}
