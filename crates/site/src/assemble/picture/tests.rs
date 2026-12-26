#[cfg(target_os = "linux")]
mod alone;
mod clean;
mod colour;
mod copies;
mod jpeg;
mod later;
mod mail;
mod memory;
mod svg;

use std::collections::BTreeSet;
use std::io::Cursor;
use std::num::NonZeroU32;
use std::sync::Arc;

use model::{Code, Fate, FileReport, Hash, Kind, Media, Path, Picture, Report, Route, Tint};

use store::Shelf;

use super::Shrinking;
use crate::assemble::found::Sent;
use crate::assemble::outputs::Outputs;
use crate::host::Shrink;
use crate::scan::Blob;

fn png(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([u8::try_from(x * 8 % 256).unwrap(), u8::try_from(y * 8 % 256).unwrap(), 90, 255])
    });
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

/// One picture placed on a site of its own.
struct Place {
    shrink: Shrink,
    /// Other files of the folder.
    sent: BTreeSet<Path>,
    shelf: Shelf,
}

impl Default for Place {
    fn default() -> Self {
        let shrink = Shrink {
            widths: [8, 16, 64].map(|width| NonZeroU32::new(width).unwrap()).into(),
            quality: 50.0,
            speed: 10,
            pixels: 10_000,
            memory: 1 << 26,
            together: 1 << 26,
            later: false,
        };
        Self { shrink, sent: BTreeSet::new(), shelf: Shelf::default() }
    }
}

impl Place {
    fn shrink(edit: impl FnOnce(&mut Shrink)) -> Self {
        let mut place = Self::default();
        edit(&mut place.shrink);
        place
    }

    /// The picture as it is served, if it is, and its line of the report.
    fn put(&mut self, bytes: &[u8], media: Media) -> (Option<Picture>, FileReport) {
        let path = "pics/canal.png".parse().unwrap();
        let blob = Blob { bytes: Arc::from(bytes), hash: Hash::of(bytes) };
        let mut report = Report::default();
        let shrinking = Shrinking { shrink: &self.shrink, sent: &self.sent };
        let sent = Sent { path: &path, media, blob: &blob };
        let mut placed =
            shrinking.place(vec![(sent, vec![None])], &mut Outputs::new(), (&self.shelf, None), &mut report).pictures;
        (placed.pop(), report.files()[0].clone())
    }
}

/// The picture under default settings.
fn served(bytes: &[u8], media: Media) -> Picture {
    let (picture, line) = Place::default().put(bytes, media);
    picture.unwrap_or_else(|| panic!("left out: {line:?}"))
}

/// The code a picture is left out with.
fn refused(place: &mut Place, bytes: &[u8], media: Media) -> Code {
    match place.put(bytes, media) {
        (None, FileReport { fate: Fate::Skipped(code), .. }) => code,
        (_, line) => panic!("not left out: {line:?}"),
    }
}

#[test]
fn a_wide_picture_gets_avif_copies_at_each_narrower_width() {
    let (picture, line) = Place::default().put(&png(32, 16), Media::Png);
    let done = picture.unwrap();
    assert_eq!(done.size, Some((32, 16)));
    let made: Vec<_> = done.variants.iter().map(|v| (v.route.as_str(), v.width)).collect();
    assert_eq!(
        made,
        [("/pics/canal.png-8w.avif", 8), ("/pics/canal.png-16w.avif", 16), ("/pics/canal.png-32w.avif", 32)]
    );
    assert!(done.variants.iter().all(|v| v.bytes.get(4..8) == Some(b"ftyp".as_slice())));
    let route: Route = "/pics/canal.png".parse().unwrap();
    assert_eq!((line.fate, line.diagnostics), (Fate::Published(Kind::Picture, route), Vec::new()));
}

#[test]
fn a_second_build_reuses_the_copies() {
    let mut place = Place::default();
    let bytes = png(32, 16);
    let first = place.put(&bytes, Media::Png).0.unwrap();
    let again = place.put(&bytes, Media::Png).0.unwrap();
    assert_eq!(first.variants[0].bytes, again.variants[0].bytes);
    assert_eq!(place.shelf.made(), 4, "three copies and the colour");
    assert_eq!((first.tint, again.tint), (Some(Tint::Red), first.tint));
    place.shrink.quality = 51.0;
    let _ = place.put(&bytes, Media::Png);
    assert_eq!(place.shelf.made(), 7, "other settings make other copies, not another colour");
}

#[test]
fn a_picture_ink_cannot_read_is_left_out() {
    assert_eq!(refused(&mut Place::default(), b"\x89PNG not really", Media::Png), Code::PictureBroken);
}

#[test]
fn a_picture_past_the_pixel_limit_is_left_out() {
    let mut place = Place::shrink(|shrink| shrink.pixels = 200);
    assert!(place.put(&png(20, 10), Media::Png).0.is_some());
    assert_eq!(refused(&mut place, &png(32, 16), Media::Png), Code::PictureBig);
    assert!(place.put(&avif(), Media::Avif).0.is_some());
    place.shrink.pixels = 199;
    assert_eq!(refused(&mut place, &avif(), Media::Avif), Code::PictureBig);
}

#[test]
fn a_copy_never_takes_the_name_of_a_file_that_was_sent() {
    let mut place = Place { sent: ["pics/canal.png-8w.avif".parse().unwrap()].into(), ..Place::default() };
    let widths: Vec<_> = place.put(&png(32, 16), Media::Png).0.unwrap().variants.iter().map(|v| v.width).collect();
    assert_eq!(widths, [16, 32]);
}

#[test]
fn a_picture_as_wide_as_the_widest_copy_has_one_of_its_own_width() {
    let mut place = Place::shrink(|shrink| shrink.widths.truncate(2));
    let mut widths = |width| {
        let picture = place.put(&png(width, 8), Media::Png).0.unwrap();
        picture.variants.iter().map(|v| v.width).collect::<Vec<_>>()
    };
    assert_eq!([widths(8), widths(16), widths(17)], [vec![], vec![8, 16], vec![8, 16]]);
}

#[test]
fn a_picture_that_alone_needs_more_memory_than_the_budget_is_left_out() {
    let mut place = Place::shrink(|shrink| shrink.memory = 100);
    assert_eq!(refused(&mut place, &png(32, 16), Media::Png), Code::PictureHeavy);
}

/// A 20x10 AVIF.
fn avif() -> Vec<u8> {
    let pixels = vec![ravif::RGBA8::new(1, 2, 3, 255); 200];
    let encoder = ravif::Encoder::new().with_speed(10);
    encoder.encode_rgba(ravif::Img::new(pixels.as_slice(), 20, 10)).unwrap().avif_file
}

#[test]
fn a_photo_taken_sideways_is_measured_and_copied_upright() {
    let picture = served(&clean::photo(clean::SIDEWAYS), Media::Jpeg);
    assert_eq!(picture.size, Some((16, 32)));
    let copy = imagesize::blob_size(&picture.variants[0].bytes).unwrap();
    assert_eq!((copy.width, copy.height), (8, 16));
}

#[test]
fn a_picture_the_page_shows_through_has_no_box() {
    let mut image = image::RgbaImage::from_pixel(32, 16, image::Rgba([200, 0, 0, 255]));
    assert_eq!(super::mean::Mean::tint(&super::mean::Mean::of(&image)), Some(Tint::Red));
    image.get_pixel_mut(3, 3).0[3] = 254;
    assert_eq!(super::mean::Mean::tint(&super::mean::Mean::of(&image)), None);
}
