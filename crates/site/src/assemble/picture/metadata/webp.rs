use bytes::Bytes;
use image::metadata::Orientation;
use img_parts::ImageEXIF;
use img_parts::riff::{RiffChunk, RiffContent};
use img_parts::webp::{self, WebP};

use super::{Container, Stain, tag};

/// WebP: RIFF chunks, those of an animation holding more inside each frame.
pub struct Webp;

/// The picture, its transparency and colours, and the frames of an animation.
const KEPT: [[u8; 4]; 7] = [
    webp::CHUNK_VP8X,
    webp::CHUNK_VP8,
    webp::CHUNK_VP8L,
    webp::CHUNK_ALPH,
    webp::CHUNK_ICCP,
    webp::CHUNK_ANIM,
    webp::CHUNK_ANMF,
];

/// What a frame of an animation is made of.
const FRAME: [[u8; 4]; 3] = [webp::CHUNK_VP8, webp::CHUNK_VP8L, webp::CHUNK_ALPH];

/// The bits of `VP8X` that say a file has EXIF and XMP; `set_exif` puts the first back when it adds one.
const MARKS: u8 = 0b0000_1100;

impl Container for Webp {
    fn clean(sent: &[u8], turned: Orientation) -> Result<Vec<u8>, Stain> {
        let mut webp = WebP::from_bytes(sent.to_vec().into())?;
        let chunks = webp.chunks_mut();
        chunks.retain(|chunk| KEPT.contains(&chunk.id()));
        for chunk in chunks {
            let id = chunk.id();
            let RiffContent::Data(bytes) = chunk.content_mut() else { continue };
            if id == webp::CHUNK_ANMF {
                *bytes = Self::frame(bytes)?;
            } else if id == webp::CHUNK_VP8X {
                let mut head = bytes.to_vec();
                if let Some(flags) = head.first_mut() {
                    *flags &= !MARKS;
                }
                *bytes = head.into();
            }
        }
        if let Some(tag) = tag(turned) {
            webp.set_exif(Some(tag.to_vec().into()));
        }
        Ok(webp.encoder().bytes().to_vec())
    }
}

impl Webp {
    /// The bytes that place a frame, before its chunks.
    const PLACE: usize = 16;

    /// A frame with only the chunks that draw it.
    fn frame(bytes: &Bytes) -> Result<Bytes, Stain> {
        let (place, chunks) = bytes.split_at_checked(Self::PLACE).ok_or(img_parts::Error::Truncated)?;
        // A file of its own, so the same reader takes its chunks apart.
        let size = u32::try_from(chunks.len() + 4).map_err(|_| img_parts::Error::Truncated)?;
        let file = [b"RIFF", size.to_le_bytes().as_slice(), b"WEBP", chunks].concat();
        let mut frame = place.to_vec();
        if let RiffContent::List { subchunks, .. } = RiffChunk::from_bytes(file.into())?.content() {
            for chunk in subchunks.iter().filter(|chunk| FRAME.contains(&chunk.id())) {
                frame.extend_from_slice(&chunk.clone().encoder().bytes());
            }
        }
        Ok(frame.into())
    }
}
