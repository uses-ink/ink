use img_parts::jpeg::{Jpeg as Parts, markers};
use zune_jpeg::errors::DecodeErrors;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;
use zune_jpeg::{JpegDecoder, JpegScale};

/// What the header of a JPEG says of the memory it takes to read, which can be at a part of its size: then no more
/// is ever made of it than its copies need.
#[derive(Debug, Clone, Copy)]
pub struct Jpeg {
    /// Its width and height as stored.
    size: (u64, u64),
    /// How many colours it is stored in.
    planes: u64,
    /// The most rows of it that are read at once.
    rows: u64,
    /// The bytes kept of the whole of it until its last scan is read, whatever size it is read at.
    kept: u64,
    /// Whether it can be read smaller.
    scales: bool,
}

/// What reading a JPEG gives: its pixels, all four parts of each, and its colour profile.
pub type Read = (Vec<u8>, Option<Vec<u8>>);

impl Jpeg {
    /// Smaller first.
    const SCALES: [JpegScale; 7] = [
        JpegScale::Eighth,
        JpegScale::Quarter,
        JpegScale::ThreeEighths,
        JpegScale::Half,
        JpegScale::FiveEighths,
        JpegScale::ThreeQuarters,
        JpegScale::SevenEighths,
    ];

    /// Reads its header.
    pub fn open(bytes: &[u8]) -> Result<Self, DecodeErrors> {
        let mut decoder = Self::decoder(bytes, None);
        decoder.decode_headers()?;
        let head = decoder.info().ok_or(DecodeErrors::FormatStatic("it has no header"))?;
        let scales = decoder.scaled_dimensions(JpegScale::Half).is_some();
        let layout = decoder.raw_output().layout().ok_or(DecodeErrors::FormatStatic("it is too large"))?;
        let factors = || layout.iter().map(|plane| (plane.horizontal_sampling_factor, plane.vertical_sampling_factor));
        let (across, down) = factors().fold((1, 1), |most, each| (most.0.max(each.0), most.1.max(each.1)));
        let blocks = |length: u16, factor: usize| usize::from(length).div_ceil(8 * factor) as u64;
        // Every colour has 64 numbers for each block it is stored in.
        let numbers: u64 = factors().map(|(across, down)| (across * down * 64) as u64).sum();
        let numbers = numbers * blocks(head.width, across) * blocks(head.height, down);
        let planes = u64::from(head.components);
        let kept = if head.sof.is_progressive() {
            2 * numbers
        } else if Self::first(bytes).is_some_and(|colours| colours < planes) {
            4 * numbers
        } else {
            0
        };
        Ok(Self { size: (u64::from(head.width), u64::from(head.height)), planes, rows: 8 * down as u64, kept, scales })
    }

    /// How many colours the first scan holds. With fewer than all, none is whole before the last scan.
    fn first(bytes: &[u8]) -> Option<u64> {
        let parts = Parts::from_bytes(bytes.to_vec().into()).ok()?;
        let scan = parts.segments().iter().find(|part| part.marker() == markers::SOS)?;
        scan.contents().first().copied().map(u64::from)
    }

    /// The smallest scale at which a length of `whole` is `least` or more; none when that is its own size.
    pub fn scale(&self, whole: u32, least: u32) -> Option<JpegScale> {
        Self::SCALES.into_iter().find(|&scale| self.scales && Self::scaled(whole, scale) >= least)
    }

    /// A length at a scale, as the decoder rounds it.
    pub fn scaled(whole: u32, scale: JpegScale) -> u32 {
        let part = |n: usize| u32::try_from(n).unwrap_or(1);
        whole.saturating_mul(part(scale.numerator())).div_ceil(part(scale.denominator()))
    }

    /// The most bytes reading it at `scale` holds at once, the pixels it gives included.
    pub fn cost(&self, scale: Option<JpegScale>) -> u64 {
        let (width, height) = self.size;
        // What is read is padded to whole blocks, of 32 pixels at most.
        let made = match scale {
            Some(scale) => {
                let at = |length: u64| (length * scale.numerator() as u64).div_ceil(scale.denominator() as u64);
                4 * at(width) * at(height) + 2 * self.planes * (at(width) + 32) * (at(height) + 32)
            }
            None => 4 * width * height,
        };
        self.kept + 8 * self.planes * self.rows * (width + 32) + made
    }

    /// Its pixels at `scale`.
    pub fn read(bytes: &[u8], scale: Option<JpegScale>) -> Result<Read, DecodeErrors> {
        let mut decoder = Self::decoder(bytes, scale);
        let pixels = decoder.decode()?;
        Ok((pixels, decoder.icc_profile()))
    }

    fn decoder(bytes: &[u8], scale: Option<JpegScale>) -> JpegDecoder<ZCursor<&[u8]>> {
        // A photo cut short is shown as far as it goes, as browsers do. Its size is checked by whoever reads it.
        let options = DecoderOptions::default()
            .set_strict_mode(false)
            .set_max_width(usize::MAX)
            .set_max_height(usize::MAX)
            .jpeg_set_out_colorspace(ColorSpace::RGBA)
            .jpeg_set_scale(scale);
        JpegDecoder::new_with_options(ZCursor::new(bytes), options)
    }
}
