use image::ImageEncoder as _;
use model::Media;
use moxcms::ColorProfile;

use super::png;

/// A picture of one colour, in Display P3.
fn wide(colour: [u8; 3]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = image::codecs::png::PngEncoder::new(&mut bytes);
    encoder.set_icc_profile(ColorProfile::new_display_p3().encode().unwrap()).unwrap();
    let pixels = colour.repeat(32 * 16);
    encoder.write_image(&pixels, 32, 16, image::ExtendedColorType::Rgb8).unwrap();
    bytes
}

#[test]
fn a_copy_has_the_colours_the_profile_means() {
    // This green of P3 is past any of sRGB, whose nearest has less red and more green.
    let sent = wide([100, 200, 100]);
    let photo = crate::assemble::picture::photo::Photo::open(&sent, Media::Png).unwrap();
    let pixel = photo.decode(&photo.reading(32), 1 << 20).unwrap().get_pixel(3, 3).0;
    assert!(pixel[0] < 90 && pixel[1] >= 200 && pixel[3] == 255, "{pixel:?}");
}

#[test]
fn a_picture_with_no_profile_is_as_it_is() {
    let sent = png(32, 16);
    let photo = crate::assemble::picture::photo::Photo::open(&sent, Media::Png).unwrap();
    assert_eq!(photo.decode(&photo.reading(32), 1 << 20).unwrap().get_pixel(1, 2).0, [8, 16, 90, 255]);
}
