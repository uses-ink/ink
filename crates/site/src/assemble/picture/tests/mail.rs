use std::io::Cursor;
use std::sync::Arc;

use image::{ImageFormat, RgbaImage};
use model::Hash;

use super::super::Shrinking;
use super::super::mail::Found;
use super::{Place, png};
use crate::scan::Blob;

/// A picture of this size in `format`, through which something shows when `alpha` is under 255.
fn drawn(width: u32, height: u32, alpha: u8, format: ImageFormat) -> Blob {
    let image = RgbaImage::from_pixel(width, height, image::Rgba([90, 60, 30, alpha]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, format).unwrap();
    blob(bytes.into_inner())
}

fn blob(bytes: Vec<u8>) -> Blob {
    Blob { hash: Hash::of(&bytes), bytes: Arc::from(bytes) }
}

/// The width of the JPEG made of a picture, when there is one. The widest copy of these is 64.
fn jpeg(place: &Place, sent: &Blob) -> Option<u32> {
    let shrinking = Shrinking { shrink: &place.shrink, sent: &place.sent };
    match shrinking.mailing(vec![Some(sent)], &place.shelf).pop() {
        Some(Found::Made(width, bytes)) => {
            assert_eq!(bytes.get(..2), Some([0xff, 0xd8].as_slice()));
            Some(width)
        }
        _ => None,
    }
}

#[test]
fn a_jpeg_is_made_of_what_is_wider_than_the_widest_copy_or_is_webp() {
    let place = Place::default();
    assert_eq!(jpeg(&place, &blob(png(65, 30))), Some(64));
    assert_eq!(jpeg(&place, &drawn(20, 10, 255, ImageFormat::WebP)), Some(20), "a webp of any width");
    assert_eq!(jpeg(&place, &drawn(200, 10, 255, ImageFormat::WebP)), Some(64));
    assert_eq!(jpeg(&place, &blob(png(64, 30))), None, "no wider than the widest copy");
    assert_eq!(jpeg(&place, &drawn(100, 50, 100, ImageFormat::Png)), None, "something shows through");
    assert_eq!(jpeg(&place, &drawn(100, 50, 255, ImageFormat::Gif)), None, "it may move");
}

#[test]
fn it_is_made_once_and_so_is_the_finding_that_none_can_be() {
    let place = Place::default();
    for (sent, width) in [(blob(png(65, 30)), Some(64)), (drawn(100, 50, 100, ImageFormat::Png), None)] {
        let before = place.shelf.made();
        assert_eq!(jpeg(&place, &sent), width);
        assert_eq!(place.shelf.made(), before + 1);
        assert_eq!(jpeg(&place, &sent), width);
        assert_eq!(place.shelf.made(), before + 1);
    }
}

#[test]
fn one_left_for_later_is_made_then() {
    let place = Place::shrink(|shrink| shrink.later = true);
    let sent = blob(png(65, 30));
    assert_eq!(jpeg(&place, &sent), None);
    assert_eq!(place.shelf.made(), 0);
    place.shrink.mail(std::slice::from_ref(&sent), &place.shelf);
    assert_eq!(jpeg(&place, &sent), Some(64));
}

/// One whose header reads and whose body does not waits for nothing once that is found: else a server would try it again
/// after every upload, and say that it still does.
#[test]
fn one_that_does_not_read_after_all_is_due_once() {
    let place = Place::shrink(|shrink| shrink.later = true);
    // Pixels that differ, so that there is a body to spoil past what the header says.
    let image = RgbaImage::from_fn(100, 50, |x, y| {
        image::Rgba([u8::try_from(x * 7 % 256).unwrap(), u8::try_from(y * 11 % 256).unwrap(), 30, 255])
    });
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::WebP).unwrap();
    let mut bytes = bytes.into_inner();
    bytes.iter_mut().skip(40).step_by(3).for_each(|byte| *byte ^= 0x5a);
    let sent = blob(bytes);
    let due = |place: &Place| {
        let shrinking = Shrinking { shrink: &place.shrink, sent: &place.sent };
        matches!(shrinking.mailing(vec![Some(&sent)], &place.shelf).pop(), Some(Found::Due(_)))
    };
    assert!(due(&place), "its header promises that it can be read");
    place.shrink.mail(std::slice::from_ref(&sent), &place.shelf);
    assert!(!due(&place) && jpeg(&place, &sent).is_none());
}
