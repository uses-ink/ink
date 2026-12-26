use std::num::NonZeroU32;

use clap::Args;
use model::Size;
use site::Limits;

use crate::command::keep::Keep;
use crate::command::source::Source;

/// What a server allows the writer whose folder a process of its own works on.
#[derive(Debug, Args)]
pub struct Allowed {
    /// Files in the folder.
    #[arg(long = "max-files", value_name = "COUNT", default_value_t = Limits::HOSTED.files)]
    files: usize,
    /// One file.
    #[arg(long = "max-file-bytes", value_name = "SIZE", default_value_t = Size(Limits::HOSTED.file_bytes))]
    file_bytes: Size,
    /// The whole folder.
    #[arg(long = "max-bytes", value_name = "SIZE", default_value_t = Size(Limits::HOSTED.total_bytes))]
    bytes: Size,
    /// The finished site.
    #[arg(long = "max-output", value_name = "SIZE", default_value_t = Size(Limits::HOSTED.output))]
    output: Size,
    /// The words of its pages that a search reads; 0 when nobody answers one.
    #[arg(long = "max-search", value_name = "SIZE", default_value_t = Size(Limits::HOSTED.search))]
    search: Size,
    /// Notes about one file.
    #[arg(long = "max-notes", value_name = "COUNT", default_value_t = Limits::HOSTED.notes)]
    notes: usize,
    /// The most memory for decoded pictures at once.
    #[arg(long, value_name = "SIZE")]
    picture_memory: Option<Size>,
    /// Widths in pixels of the copies made of each wider picture.
    #[arg(long, value_name = "PIXELS", value_delimiter = ',')]
    widths: Vec<NonZeroU32>,
    /// The most to keep of their pictures between builds.
    #[arg(long, value_name = "SIZE", default_value_t = Keep::MOST)]
    cache_bytes: Size,
}

impl Allowed {
    /// Holds `source` to it.
    pub fn hold(&self, source: &mut Source) {
        let limits = &mut source.limits;
        (limits.files, limits.file_bytes, limits.total_bytes) = (self.files, self.file_bytes.0, self.bytes.0);
        (limits.output, limits.search, limits.notes) = (self.output.0, self.search.0, self.notes);
        if let Some(Size(memory)) = self.picture_memory {
            (source.shrink.memory, source.shrink.together) = (memory, memory);
        }
        if !self.widths.is_empty() {
            source.shrink.widths.clone_from(&self.widths);
        }
        source.keep.most = self.cache_bytes;
    }
}
