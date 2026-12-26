use std::io::Read as _;

use gif::{DecodeOptions, Encoder, MemoryLimit};
use image::metadata::Orientation;
use model::Reason;

use super::{Container, Stain};

/// GIF: frames, and between them blocks for comments, XMP and whatever else a program liked to keep. It is written
/// again from its frames as they are compressed, so no pixel changes.
pub struct Gif;

impl Gif {
    const END: u8 = 0x3b;
}

impl Container for Gif {
    /// A GIF cannot say it is turned.
    fn clean(sent: &[u8], _turned: Orientation) -> Result<Vec<u8>, Stain> {
        let mut options = DecodeOptions::new();
        options.skip_frame_decoding(true);
        // A frame that stays compressed takes no more than it took in the file.
        options.set_memory_limit(MemoryLimit::Unlimited);
        // Some programs leave out the byte that ends it, and every browser shows the frames; one byte more ends it here.
        let mut from = options.read_info(sent.chain(&[Self::END][..]))?;
        let palette = from.global_palette().unwrap_or_default();
        let mut to = Encoder::new(Vec::with_capacity(sent.len()), from.width(), from.height(), palette)?;
        let mut drawn = false;
        while let Some(frame) = from.read_next_frame()?.cloned() {
            // How often it plays may be said anywhere before the first frame, and must be here.
            if !std::mem::replace(&mut drawn, true) {
                to.set_repeat(from.repeat())?;
            }
            to.write_lzw_pre_encoded_frame(&frame)?;
        }
        if !drawn {
            return Err(Stain::Broken(Reason::of("it holds no frame")));
        }
        Ok(to.into_inner()?)
    }
}

impl From<gif::DecodingError> for Stain {
    fn from(error: gif::DecodingError) -> Self {
        Self::Broken(Reason::of(error))
    }
}

impl From<gif::EncodingError> for Stain {
    fn from(error: gif::EncodingError) -> Self {
        Self::Broken(Reason::of(error))
    }
}
