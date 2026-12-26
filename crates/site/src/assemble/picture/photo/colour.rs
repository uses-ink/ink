use image::RgbaImage;
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};

/// The colours of a picture as its profile means them, made those every screen takes for granted: a copy has no
/// profile of its own.
pub struct Colour;

impl Colour {
    /// Changes the pixels of `image` from what `profile` says they are to sRGB. One that is broken, or is not of
    /// red, green and blue, says nothing, as it does to a browser.
    pub fn plain(image: &mut RgbaImage, profile: &[u8]) {
        let Ok(profile) = ColorProfile::new_from_slice(profile) else { return };
        if profile.color_space != DataColorSpace::Rgb {
            return;
        }
        let (plain, options) = (ColorProfile::new_srgb(), TransformOptions::default());
        let Ok(change) = profile.create_transform_8bit(Layout::Rgba, &plain, Layout::Rgba, options) else { return };
        // Row by row, for a second copy of the whole picture is in no budget.
        let Ok(width) = usize::try_from(image.width()) else { return };
        let mut row = Vec::with_capacity(width * 4);
        for pixels in image.chunks_exact_mut((width * 4).max(1)) {
            row.clear();
            row.extend_from_slice(pixels);
            if change.transform(&row, pixels).is_err() {
                pixels.copy_from_slice(&row);
            }
        }
    }
}
