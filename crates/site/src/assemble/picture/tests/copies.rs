use std::io::Cursor;

use model::Media;

use super::{png, served};

#[test]
fn an_animated_picture_gets_no_still_copies() {
    let sent = png(32, 16);
    assert!(!served(&sent, Media::Png).variants.is_empty());
    let mut png = img_parts::png::Png::from_bytes(sent.into()).unwrap();
    let frames = bytes::Bytes::from_static(&[0, 0, 0, 1, 0, 0, 0, 0]);
    png.chunks_mut().insert(1, img_parts::png::PngChunk::new(*b"acTL", frames));
    assert_eq!(served(&png.encoder().bytes(), Media::Png).variants.len(), 0);
}

#[test]
fn a_still_webp_gets_copies() {
    let mut webp = Cursor::new(Vec::new());
    image::RgbaImage::new(32, 16).write_to(&mut webp, image::ImageFormat::WebP).unwrap();
    assert_eq!(served(&webp.into_inner(), Media::Webp).variants.len(), 3);
}

#[test]
fn what_cannot_be_seen_colours_no_smaller_copy() {
    let under = |hidden: u8| {
        let image = image::RgbaImage::from_fn(32, 16, |x, _| {
            image::Rgba(if x % 2 == 0 { [0, 0, 200, 255] } else { [hidden, 0, 0, 0] })
        });
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        served(&bytes.into_inner(), Media::Png).variants[0].bytes.clone()
    };
    assert_eq!(under(0), under(255));
}
