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

    /// Makes it of `full`, through which nothing shows, as JPEG.
    pub fn jpeg(self, full: &RgbaImage, quality: u8) -> Result<Vec<u8>, Box<dyn Error>> {
        let small = self.resized(full)?;
        let mut jpeg = Vec::new();
        let (width, height) = (u16::try_from(self.width)?, u16::try_from(self.height)?);
        jpeg_encoder::Encoder::new(&mut jpeg, quality).encode(
            small.buffer(),
            width,
            height,
            jpeg_encoder::ColorType::Rgba,
        )?;
        Ok(jpeg)
    }
}
