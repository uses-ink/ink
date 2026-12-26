use look::Palette;
use png::{BitDepth, ColorType, DeflateCompression, Encoder, Filter};
use vello_cpu::Pixmap;

/// The colours a card is kept in: the ground, and steps from there to its two inks. Sixteen are enough for the edges of
/// letters this large, and take a quarter of the bytes that all of them do, and a tenth of the time.
pub struct Inks<'a>(&'a Palette);

/// The number of a colour for each share of the ink a pixel has, in an even place of a row and in an odd one.
type Numbers = [[u8; 256]; 2];

impl<'a> Inks<'a> {
    /// Steps to the ink of the title.
    const BOLD: u8 = 9;
    /// Steps to the ink of the site's name.
    const LIGHT: u8 = 6;
    /// The first follow the ground, and the others them.
    const TEXT: Numbers = Self::numbers(Self::BOLD, 0);
    const FAINT: Numbers = Self::numbers(Self::LIGHT, Self::BOLD);
    /// How hard zlib tries, of 9: at the usual 6 a card takes 3.6 ms and 10.0 kB, at this 2.6 ms and 10.5 kB.
    const LEVEL: u8 = 5;
    /// How many bytes of a row are looked at together: 32 pixels, of an even number that fill a row.
    const PART: usize = 128;

    /// Those of a look.
    pub const fn of(palette: &'a Palette) -> Self {
        Self(palette)
    }

    #[expect(clippy::cast_possible_truncation, clippy::indexing_slicing, reason = "a constant")]
    const fn numbers(steps: u8, before: u8) -> Numbers {
        let mut numbers = [[0; 256]; 2];
        let mut share = 0;
        while share < 256 {
            let step = (2 * share * steps as usize + 255) / (2 * 255);
            let number = if step == 0 { 0 } else { before + step as u8 };
            numbers[0][share] = number << 4;
            numbers[1][share] = number;
            share += 1;
        }
        numbers
    }

    /// What was drawn on no ground, as a PNG of these alone. Above `below` there is the site's name, and from there on the
    /// title.
    pub fn few(&self, pixels: &Pixmap, below: f32) -> Option<Vec<u8>> {
        let (width, height) = (pixels.width(), pixels.height());
        let mut packed = Vec::with_capacity(usize::from(width).div_ceil(2) * usize::from(height));
        for (y, row) in (0..height).zip(pixels.data_as_u8_slice().chunks_exact(usize::from(width) * 4)) {
            let [even, odd] = if f32::from(y) < below { &Self::FAINT } else { &Self::TEXT };
            // Most of a card is ground, whole rows of it and long parts of others.
            for part in row.chunks(Self::PART) {
                if [0; Self::PART].starts_with(part) {
                    packed.resize(packed.len() + part.len().div_ceil(8), 0);
                    continue;
                }
                let (pairs, _) = part.as_chunks::<8>();
                packed.extend(pairs.iter().map(|[.., a, _, _, _, b]| {
                    let number =
                        |all: &[u8; 256], share: &u8| all.get(usize::from(*share)).copied().unwrap_or_default();
                    number(even, a) | number(odd, b)
                }));
            }
        }
        // The numbers of colours are not to be added up, and most rows are of one.
        Self::png(pixels, (ColorType::Indexed, BitDepth::Four), Filter::NoFilter, Some(self.colours()), &packed)
    }

    /// Every colour, by its number.
    fn colours(&self) -> Vec<u8> {
        let Palette { ground, text, faint } = *self.0;
        let ramp = |ink: [u8; 3], steps: u8| {
            (1..=steps).flat_map(move |step| {
                ground.into_iter().zip(ink).map(move |(from, to)| {
                    let (from, to, step, steps) = (u16::from(from), u16::from(to), u16::from(step), u16::from(steps));
                    u8::try_from((from * (steps - step) + to * step + steps / 2) / steps).unwrap_or(u8::MAX)
                })
            })
        };
        ground.into_iter().chain(ramp(text, Self::BOLD)).chain(ramp(faint, Self::LIGHT)).collect()
    }

    /// The same with every colour there is, less the transparency, of which there is none.
    pub fn all(pixels: &Pixmap) -> Option<Vec<u8>> {
        let solid: Vec<u8> = pixels.data().iter().flat_map(|pixel| [pixel.r, pixel.g, pixel.b]).collect();
        Self::png(pixels, (ColorType::Rgb, BitDepth::Eight), Filter::Up, None, &solid)
    }

    fn png(
        pixels: &Pixmap,
        (colour, depth): (ColorType, BitDepth),
        filter: Filter,
        palette: Option<Vec<u8>>,
        rows: &[u8],
    ) -> Option<Vec<u8>> {
        let mut png = Vec::new();
        let mut encoder = Encoder::new(&mut png, pixels.width().into(), pixels.height().into());
        encoder.set_color(colour);
        encoder.set_depth(depth);
        if let Some(palette) = palette {
            encoder.set_palette(palette);
        }
        encoder.set_deflate_compression(DeflateCompression::Level(Self::LEVEL));
        encoder.set_filter(filter);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(rows).ok()?;
        writer.finish().ok()?;
        Some(png)
    }
}

#[cfg(test)]
mod tests {
    use look::Poster;
    use model::Look;
    use strum::VariantArray as _;

    use super::Inks;

    #[test]
    fn a_ramp_ends_in_its_ink_and_the_ground_is_the_first_colour() {
        for look in Look::VARIANTS {
            let palette = Poster::of(*look).palette;
            let colours = Inks::of(&palette).colours();
            let colour = |number: u8| &colours[usize::from(number) * 3..][..3];
            assert_eq!(colours.len(), 16 * 3);
            for ([even, odd], ink) in [(Inks::TEXT, palette.text), (Inks::FAINT, palette.faint)] {
                assert_eq!((colour(odd[0]), colour(odd[255])), (&palette.ground[..], &ink[..]), "{look}");
                assert!(odd.is_sorted() && even.iter().zip(odd).all(|(even, odd)| *even == odd << 4));
            }
        }
    }
}
