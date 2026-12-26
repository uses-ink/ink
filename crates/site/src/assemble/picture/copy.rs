use std::error::Error;

use fast_image_resize::images::{Image, ImageRef};
use fast_image_resize::{PixelType, ResizeOptions, Resizer};
use image::RgbaImage;
use rgb::FromSlice as _;
use store::Avif;

/// A smaller copy of a picture: its width, and its height in proportion.
#[derive(Debug, Clone, Copy)]
pub struct Copy {
    width: u32,
    height: u32,
}

impl Copy {
    /// The most bytes the encoder holds for a pixel of a copy, whether or not something shows through: measured, as is
    /// the one below, and held to by tests.
    const PIXEL: u64 = 40;

    /// How many for a copy of any size.
    const ANY: u64 = 6 << 20;

    /// The most bytes of a JPEG: the least any messenger is known to take for a link preview, `WhatsApp`'s 600 KB.
    pub const HEAVIEST: u32 = 600_000;

    /// The copy `width` wide of a picture of this size.
    pub fn of(size: (u32, u32), width: u32) -> Self {
        let height = u64::from(size.1) * u64::from(width) / u64::from(size.0).max(1);
        Self { width, height: u32::try_from(height).unwrap_or(u32::MAX).max(1) }
    }

    /// The most bytes making it holds at once, beside a picture read at this size: the rows that were made shorter, and
    /// the whole once more when something shows through; then the copy, and what encodes it.
    pub fn cost(self, read: (u32, u32), clear: bool) -> u64 {
        let area = |width: u32, height: u32| u64::from(width) * u64::from(height);
        let copy = area(self.width, self.height);
        let whole = if clear { area(read.0, read.1) } else { 0 };
        let resized = 4 * (whole + area(read.0, self.height));
        4 * copy + resized.max(Self::PIXEL * copy + Self::ANY)
    }

    /// Its pixels, of `full`.
    fn resized(self, full: &RgbaImage) -> Result<Image<'static>, Box<dyn Error>> {
        let Self { width, height } = self;
        let from = ImageRef::new(full.width(), full.height(), full, PixelType::U8x4)?;
        let mut small = Image::new(width, height, PixelType::U8x4);
        // Weighing colours by how much of them shows takes a second copy, and changes nothing where all does.
        let clear = full.pixels().any(|pixel| pixel.0[3] < u8::MAX);
        Resizer::new().resize(&from, &mut small, &ResizeOptions::new().use_alpha(clear))?;
        Ok(small)
    }

    /// Makes it of `full` as AVIF.
    pub fn encode(self, full: &RgbaImage, recipe: &Avif) -> Result<Vec<u8>, Box<dyn Error>> {
        let Self { width, height } = self;
        let small = self.resized(full)?;
        let (w, h) = (usize::try_from(width)?, usize::try_from(height)?);
        // In one piece: it is cut into as many as there are threads otherwise, and has other bytes on another machine.
        let avif =
            ravif::Encoder::new().with_quality(recipe.quality).with_speed(recipe.speed).with_num_threads(Some(1));
        Ok(avif.encode_rgba(ravif::Img::new(small.buffer().as_rgba(), w, h))?.avif_file)
    }

    /// Makes it of `full`, through which nothing shows, as JPEG: at `quality`, or else at the best quality under it at
    /// which it is at most `most` bytes. One that is larger even at the worst is made at the worst.
    pub fn jpeg(self, full: &RgbaImage, quality: u8, most: u32) -> Result<Vec<u8>, Box<dyn Error>> {
        let small = self.resized(full)?;
        let (width, height) = (u16::try_from(self.width)?, u16::try_from(self.height)?);
        let at = |quality| -> Result<Vec<u8>, Box<dyn Error>> {
            let mut jpeg = Vec::new();
            let mut encoder = jpeg_encoder::Encoder::new(&mut jpeg, quality);
            encoder.set_optimized_huffman_tables(true);
            encoder.encode(small.buffer(), width, height, jpeg_encoder::ColorType::Rgba)?;
            Ok(jpeg)
        };
        let most = usize::try_from(most)?;
        let first = at(quality)?;
        if first.len() <= most {
            return Ok(first);
        }
        let (mut low, mut high, mut best) = (1, quality.saturating_sub(1), None);
        while low <= high {
            let middle = low.midpoint(high);
            let jpeg = at(middle)?;
            if jpeg.len() <= most {
                (low, best) = (middle + 1, Some(jpeg));
            } else {
                high = middle - 1;
            }
        }
        // Too large even at the worst, which only a picture many screens long is.
        best.map_or_else(|| at(1), Ok)
    }
}
