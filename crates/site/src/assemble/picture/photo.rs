mod colour;
pub mod jpeg;

use std::io::Cursor;

use image::codecs::{png::PngDecoder, webp::WebPDecoder};
use image::metadata::Orientation;
use image::{ColorType, DynamicImage, ImageDecoder, ImageError, ImageReader, RgbaImage};
use model::{Media, Problem, Reason, Size};

use super::copy::Copy;
use colour::Colour;
use jpeg::Jpeg;
use zune_jpeg::JpegScale;

/// A picture of pixels whose header was read: what ink must know of it before it decodes it.
pub struct Photo<'a> {
    bytes: &'a [u8],
    media: Media,
    /// Its width and height as a reader sees it, turned as its camera says.
    pub size: (u32, u32),
    /// How far it must be turned.
    pub turned: Orientation,
    colour: ColorType,
    /// What more is known of a JPEG.
    jpeg: Option<Jpeg>,
}

/// How a picture is read for the copies made of it.
#[derive(Debug, Clone, Copy)]
pub struct Reading {
    /// The size it is read at, as a reader sees it.
    pub size: (u32, u32),
    /// The most bytes reading it and making the copies holds at once.
    pub cost: u64,
    scale: Option<JpegScale>,
}

impl<'a> Photo<'a> {
    /// The most bytes reading a header may allocate, colour profile and other metadata included.
    const HEADER: u64 = 1 << 24;

    /// Reads the header of a JPEG, PNG, WebP or GIF.
    pub fn open(bytes: &'a [u8], media: Media) -> Result<Self, Problem> {
        let mut decoder = Self::decoder(bytes, Self::HEADER).map_err(|error| Self::broken(&error))?;
        let turned = decoder.orientation().unwrap_or(Orientation::NoTransforms);
        let (width, height) = decoder.dimensions();
        let size = if Self::sideways(turned) { (height, width) } else { (width, height) };
        let jpeg = match media {
            Media::Jpeg => Some(Jpeg::open(bytes).map_err(|error| Self::broken(&error))?),
            _ => None,
        };
        Ok(Self { bytes, media, size, turned, colour: decoder.color_type(), jpeg })
    }

    /// How many bytes it was sent in.
    pub fn sent(&self) -> u64 {
        self.bytes.len() as u64
    }

    /// How to read it for copies of which the widest is `widest`: no larger than they need, when it can be read smaller.
    pub fn reading(&self, widest: u32) -> Reading {
        let scale = self.jpeg.and_then(|jpeg| jpeg.scale(self.size.0, widest));
        let at = |length| scale.map_or(length, |scale| Jpeg::scaled(length, scale));
        let size = (at(self.size.0), at(self.size.1));
        let pixels = u64::from(size.0) * u64::from(size.1);
        // It is read as stored; turning it, or making it RGBA, holds a second copy beside the first.
        let read = if let Some(jpeg) = self.jpeg {
            jpeg.cost(scale).max(if Self::sideways(self.turned) { 8 * pixels } else { 0 })
        } else {
            let each = u64::from(self.colour.bytes_per_pixel());
            pixels.saturating_mul(each + each.max(4))
        };
        let copies = 4 * pixels + Copy::of(self.size, widest).cost(size, self.colour.has_alpha());
        Reading { size, cost: read.max(copies), scale }
    }

    /// Its pixels, upright and in sRGB, read in no more than `memory` bytes.
    pub fn decode(&self, reading: &Reading, memory: u64) -> Result<RgbaImage, Problem> {
        let (mut image, profile) = match self.jpeg {
            Some(_) => {
                let (pixels, profile) = Jpeg::read(self.bytes, reading.scale).map_err(|error| Self::broken(&error))?;
                let (width, height) = reading.size;
                let stored = if Self::sideways(self.turned) { (height, width) } else { (width, height) };
                let image = RgbaImage::from_raw(stored.0, stored.1, pixels)
                    .ok_or_else(|| Self::broken(&"its size is not what it says"))?;
                (image.into(), profile)
            }
            None => self.plain(memory)?,
        };
        image.apply_orientation(self.turned);
        let mut image = image.into_rgba8();
        if let Some(profile) = profile {
            Colour::plain(&mut image, &profile);
        }
        Ok(image)
    }

    fn plain(&self, memory: u64) -> Result<(DynamicImage, Option<Vec<u8>>), Problem> {
        let decoded = Self::decoder(self.bytes, memory).and_then(|mut decoder| {
            let profile = decoder.icc_profile()?;
            DynamicImage::from_decoder(decoder).map(|image| (image, profile))
        });
        decoded.map_err(|error| match error {
            ImageError::Limits(_) => Self::heavy(memory),
            error => Self::broken(&error),
        })
    }

    /// Whether it is, or may be, animated: a copy would be a still.
    pub fn moves(&self) -> bool {
        let bytes = Cursor::new(self.bytes);
        match self.media {
            Media::Jpeg => false,
            Media::Png => PngDecoder::new(bytes).and_then(|png| png.is_apng()).unwrap_or(true),
            Media::Webp => WebPDecoder::new(bytes).map_or(true, |webp| webp.has_animation()),
            _ => true,
        }
    }

    /// It takes more than `memory` bytes to decode.
    pub fn heavy(memory: u64) -> Problem {
        Problem::PictureHeavy { limit: Size(memory) }
    }

    /// It could not be read, for this reason.
    pub fn broken(error: &dyn std::fmt::Display) -> Problem {
        Problem::PictureBroken { reason: Reason::of(error) }
    }

    fn decoder(bytes: &[u8], memory: u64) -> Result<impl ImageDecoder + '_, ImageError> {
        let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(ImageError::IoError)?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(memory);
        reader.limits(limits);
        reader.into_decoder()
    }

    fn sideways(turned: Orientation) -> bool {
        use Orientation::{Rotate90, Rotate90FlipH, Rotate270, Rotate270FlipH};
        matches!(turned, Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH)
    }
}
