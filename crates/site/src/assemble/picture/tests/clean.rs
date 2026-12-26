use std::io::Cursor;

use model::{Code, Media};

use super::{Place, avif, png, refused, served};

/// A 32x16 JPEG with this EXIF block.
pub fn photo(exif: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut bytes);
    image::ImageEncoder::set_exif_metadata(&mut encoder, exif.to_vec()).unwrap();
    encoder.encode_image(&image::RgbImage::new(32, 16)).unwrap();
    bytes
}

pub const SIDEWAYS: &[u8] = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";

pub fn holds(bytes: &[u8], text: &[u8]) -> bool {
    bytes.windows(text.len()).any(|at| at == text)
}

#[test]
fn a_photo_is_served_without_what_its_camera_wrote() {
    let place = [SIDEWAYS, b"GPS 0.0000,0.0000"].concat();
    let mut sent = photo(&place);
    // A comment after the first marker, and the second image phones append after the end of the first.
    sent.splice(2..2, *b"\xff\xfe\x00\x0eGPS comment.");
    sent.extend(photo(&place));
    assert!(holds(&sent, b"GPS"));
    let served = served(&sent, Media::Jpeg).bytes;
    assert!(!holds(&served, b"GPS"), "no metadata is left");
    assert!(served.ends_with(b"\xff\xd9") && served.windows(2).filter(|at| *at == b"\xff\xd8").count() == 1);
    let mut decoder = image::codecs::jpeg::JpegDecoder::new(Cursor::new(served.as_ref())).unwrap();
    let turned = image::ImageDecoder::orientation(&mut decoder).unwrap();
    assert_eq!(turned, image::metadata::Orientation::Rotate90, "a turned photo still says it is turned");
}

#[test]
fn a_png_and_a_webp_lose_their_text_too() {
    let text = img_parts::png::PngChunk::new(*b"tEXt", bytes::Bytes::from_static(b"Place\0GPS"));
    let mut png = img_parts::png::Png::from_bytes(png(32, 16).into()).unwrap();
    png.chunks_mut().insert(1, text);
    let sent = png.encoder().bytes().to_vec();
    assert!(holds(&sent, b"GPS"));
    assert!(!holds(&served(&sent, Media::Png).bytes, b"GPS"));

    let mut webp = Cursor::new(Vec::new());
    image::RgbaImage::new(32, 16).write_to(&mut webp, image::ImageFormat::WebP).unwrap();
    let mut webp = img_parts::webp::WebP::from_bytes(webp.into_inner().into()).unwrap();
    img_parts::ImageEXIF::set_exif(&mut webp, Some(bytes::Bytes::from_static(b"GPS")));
    let sent = webp.encoder().bytes().to_vec();
    assert!(holds(&sent, b"GPS"));
    assert!(!holds(&served(&sent, Media::Webp).bytes, b"GPS"));
}

/// A box of this kind.
fn boxed(kind: [u8; 4], body: &[u8]) -> Vec<u8> {
    let size = u32::try_from(body.len() + 8).unwrap();
    [size.to_be_bytes().as_slice(), &kind, body].concat()
}

#[test]
fn an_avif_that_holds_more_than_a_picture_is_left_out() {
    let refuse = |sent: &[u8]| refused(&mut Place::default(), sent, Media::Avif);
    assert_eq!(served(&avif(), Media::Avif).bytes.as_ref(), avif());
    // The one item of the picture, called an Exif block instead.
    let mut exif = avif();
    let at = exif.windows(8).position(|at| at.starts_with(b"av01") && at.get(4) == Some(&0)).unwrap();
    exif[at..at + 4].copy_from_slice(b"Exif");
    assert_eq!(refuse(&exif), Code::PictureMetadata);
    assert_eq!(refuse(&[avif(), boxed(*b"uuid", b"GPS")].concat()), Code::PictureMetadata);
    assert_eq!(refuse(&[avif(), boxed(*b"free", b"GPS")].concat()), Code::PictureMetadata);
    assert!(Place::default().put(&[avif(), boxed(*b"free", &[0; 9])].concat(), Media::Avif).0.is_some());
    assert_eq!(refuse(&[avif(), b"Exif".to_vec()].concat()), Code::PictureBroken, "no box at all");
    assert_eq!(refuse(&[avif(), boxed(*b"mdat", b"GPS")].concat()), Code::PictureMetadata, "bytes of no item");
    assert!(Place::default().put(&[avif(), boxed(*b"mdat", &[0; 9])].concat(), Media::Avif).0.is_some());
    // The item starts past bytes that are none of it.
    let mut padded = avif();
    let at = padded.windows(4).position(|at| at == b"iloc").unwrap();
    let size = u32::from_be_bytes(padded[at - 4..at].try_into().unwrap()) as usize;
    let offset = at - 4 + size - 8;
    let start = u32::from_be_bytes(padded[offset..offset + 4].try_into().unwrap());
    padded[offset..offset + 4].copy_from_slice(&(start + 3).to_be_bytes());
    let coded = padded.windows(4).position(|at| at == b"mdat").unwrap();
    let grown = u32::from_be_bytes(padded[coded - 4..coded].try_into().unwrap()) + 3;
    padded[coded - 4..coded].copy_from_slice(&grown.to_be_bytes());
    padded.splice(coded + 4..coded + 4, *b"GPS");
    assert_eq!(refuse(&padded), Code::PictureMetadata, "bytes before an item");
    // A property called something else is one no reader of pictures knows.
    let mut odd = avif();
    let at = odd.windows(4).position(|at| at == b"pixi").unwrap();
    odd[at..at + 4].copy_from_slice(b"uuid");
    assert_eq!(refuse(&odd), Code::PictureMetadata);
    // The length of the one item is the last thing its list says.
    let mut endless = avif();
    let at = endless.windows(4).position(|at| at == b"iloc").unwrap();
    let size = u32::from_be_bytes(endless[at - 4..at].try_into().unwrap()) as usize;
    endless[at + size - 8..at + size - 4].fill(0);
    assert_eq!(refuse(&endless), Code::PictureMetadata, "an item without an end");
}

/// A GIF of two frames that plays for ever.
fn moving() -> Vec<u8> {
    let mut gif = gif::Encoder::new(Vec::new(), 4, 2, &[200, 30, 30, 20, 20, 20]).unwrap();
    gif.set_repeat(gif::Repeat::Infinite).unwrap();
    for pixels in [[0, 1, 0, 1, 0, 1, 0, 1], [1; 8]] {
        gif.write_frame(&gif::Frame { delay: 7, ..gif::Frame::from_indexed_pixels(4, 2, pixels, Some(1)) }).unwrap();
    }
    gif.into_inner().unwrap()
}

#[test]
fn a_gif_with_no_frame_is_broken() {
    let bare = b"GIF89a\x01\0\x01\0\0\0\0;rest";
    assert_eq!(refused(&mut Place::default(), bare, Media::Gif), Code::PictureBroken);
}

#[test]
fn a_gif_loses_its_comments_and_no_pixel() {
    let mut gif = gif::Encoder::new(Vec::new(), 4, 2, &[200, 30, 30, 20, 20, 20]).unwrap();
    gif.write_raw_extension(gif::AnyExtension(0xfe), &[b"GPS 0.0000"]).unwrap();
    let head = gif.into_inner().unwrap();
    let plain = moving();
    let comment = head.strip_suffix(b";").unwrap();
    // The same palette opens both, so what follows it here is the comment, and there the frames.
    let start = 13 + 6;
    let sent = [comment, &plain[start..]].concat();
    assert!(holds(&sent, b"GPS"));
    let clean = served(&sent, Media::Gif).bytes;
    assert!(!holds(&clean, b"GPS"));
    let seen = |bytes: &[u8]| {
        let mut from = gif::DecodeOptions::new().read_info(bytes).unwrap();
        let mut frames = Vec::new();
        while let Some(frame) = from.read_next_frame().unwrap() {
            frames.push((frame.delay, frame.dispose, frame.transparent, frame.buffer.to_vec()));
        }
        (frames, from.repeat(), from.global_palette().map(<[u8]>::to_vec))
    };
    assert_eq!(seen(&clean), seen(&plain));
    assert_eq!(seen(&clean).0.len(), 2);
    let endless = plain.strip_suffix(b";").unwrap();
    assert_eq!(served(endless, Media::Gif).bytes, clean, "the byte that ends it is missing");
    assert_eq!(refused(&mut Place::default(), &endless[..endless.len() - 2], Media::Gif), Code::PictureBroken);
}

#[test]
fn a_picture_is_cleaned_as_what_it_is_not_as_what_it_is_called() {
    let sent = photo(&[SIDEWAYS, b"GPS"].concat());
    for name in [Media::Avif, Media::Svg, Media::Gif, Media::Png] {
        let picture = served(&sent, name);
        assert_eq!(picture.media, Media::Jpeg);
        assert!(!holds(&picture.bytes, b"GPS"), "called {name}");
    }
    assert_eq!(refused(&mut Place::default(), b"GPS 0.0000", Media::Svg), Code::PictureBroken);
}

#[test]
fn a_chunk_no_list_names_is_left_behind() {
    let mut png = img_parts::png::Png::from_bytes(png(32, 16).into()).unwrap();
    png.chunks_mut().insert(1, img_parts::png::PngChunk::new(*b"caBX", bytes::Bytes::from_static(b"GPS")));
    let sent = [png.encoder().bytes().to_vec(), b"GPS after the end".to_vec()].concat();
    assert!(!holds(&served(&sent, Media::Png).bytes, b"GPS"));
}

#[test]
fn a_frame_of_a_webp_keeps_only_what_draws_it() {
    let mut still = Cursor::new(Vec::new());
    image::RgbaImage::new(8, 8).write_to(&mut still, image::ImageFormat::WebP).unwrap();
    let pixels = img_parts::webp::WebP::from_bytes(still.into_inner().into()).unwrap();
    let pixels = pixels.chunk_by_id(*b"VP8L").unwrap().clone().encoder().bytes();
    let chunk = |id: &[u8; 4], body: &[u8]| {
        let pad = vec![0; body.len() % 2];
        [id.as_slice(), &u32::try_from(body.len()).unwrap().to_le_bytes(), body, &pad].concat()
    };
    let frame = [&[0, 0, 0, 0, 0, 0, 7, 0, 0, 7, 0, 0, 100, 0, 0, 0][..], &pixels, &chunk(b"JUNK", b"GPS")].concat();
    let chunks = [
        chunk(b"VP8X", &[0b0000_0110, 0, 0, 0, 7, 0, 0, 7, 0, 0]),
        chunk(b"ANIM", &[0; 6]),
        chunk(b"ANMF", &frame),
        chunk(b"XMP ", b"GPS"),
    ];
    let sent = chunk(b"RIFF", &[b"WEBP".to_vec(), chunks.concat()].concat());
    let picture = served(&sent, Media::Webp);
    assert!(!holds(&picture.bytes, b"GPS") && holds(&picture.bytes, &pixels));
    assert_eq!(picture.bytes[20], 0b0000_0010, "it no longer says it has xmp");
    assert_eq!(picture.size, Some((8, 8)));
}
