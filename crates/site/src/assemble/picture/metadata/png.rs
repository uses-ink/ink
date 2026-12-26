use image::metadata::Orientation;
use img_parts::ImageEXIF;

use super::{Container, Stain, tag};

/// PNG and APNG: chunks after a signature.
pub struct Png;

/// The picture, its palette, transparency, colours and size, and the frames of an animation.
const KEPT: [&[u8; 4]; 17] = [
    b"IHDR", b"PLTE", b"IDAT", b"IEND", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"iCCP", b"cICP", b"mDCV", b"cLLI",
    b"sBIT", b"pHYs", b"acTL", b"fcTL", b"fdAT",
];

impl Container for Png {
    fn clean(sent: &[u8], turned: Orientation) -> Result<Vec<u8>, Stain> {
        let mut png = img_parts::png::Png::from_bytes(sent.to_vec().into())?;
        png.chunks_mut().retain(|chunk| KEPT.contains(&&chunk.kind()));
        if let Some(tag) = tag(turned) {
            png.set_exif(Some(tag.to_vec().into()));
        }
        Ok(png.encoder().bytes().to_vec())
    }
}
