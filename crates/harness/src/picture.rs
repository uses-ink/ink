use std::io::Cursor;

/// Real pictures for cases, made on the spot so fixtures hold no binary files.
pub struct Png;

impl Png {
    /// A PNG of this size, a colour gradient.
    ///
    /// # Panics
    /// When the encoder fails, which it does not for a valid size.
    #[must_use]
    pub fn gradient(width: u32, height: u32) -> Vec<u8> {
        let image = image::RgbaImage::from_fn(width, height, |x, y| {
            let shade = |n: u32, of: u32| u8::try_from(n * 255 / of.max(1)).unwrap_or(u8::MAX);
            image::Rgba([shade(x, width), shade(y, height), 120, 255])
        });
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap_or_else(|e| panic!("png {width}x{height}: {e}"));
        bytes.into_inner()
    }
}
