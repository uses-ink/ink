use image::RgbaImage;
use model::Tint;

/// The mean colour of a picture.
pub struct Mean;

impl Mean {
    /// It, as three bytes; none when any of the page shows through the picture. Channels are averaged as light,
    /// near enough, by their squares.
    pub fn of(image: &RgbaImage) -> Vec<u8> {
        if image.pixels().any(|pixel| pixel.0[3] < u8::MAX) {
            return Vec::new();
        }
        let mut sums = [0_u64; 3];
        for pixel in image.pixels() {
            for (sum, part) in sums.iter_mut().zip(pixel.0) {
                *sum += u64::from(part).pow(2);
            }
        }
        let count = u64::from(image.width()) * u64::from(image.height());
        let mean = |sum: u64| u8::try_from((sum / count.max(1)).isqrt()).unwrap_or(u8::MAX);
        sums.map(mean).to_vec()
    }

    /// The tint of a picture from its mean.
    pub fn tint(mean: &[u8]) -> Option<Tint> {
        mean.try_into().ok().map(Tint::nearest)
    }
}
