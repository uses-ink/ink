//! That a picture takes no more memory than ink says it will, and that ink does not cry wolf: a host's machine is planned
//! by that.

use image::RgbImage;
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use model::Media;
use peak_alloc::PeakAlloc;
use store::Avif;

use crate::assemble::picture::copy::Copy;
use crate::assemble::picture::photo::Photo;
use crate::assemble::picture::photo::jpeg::Jpeg;

#[global_allocator]
static MEMORY: PeakAlloc = PeakAlloc;

fn scene(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, y| {
        let part = |n: u32| u8::try_from(n % 256).unwrap();
        image::Rgb([part(x / 5), part(y / 3), part((x / 90 + y / 70) * 60)])
    })
}

fn jpeg(sampling: SamplingFactor, edit: impl FnOnce(&mut Encoder<&mut Vec<u8>>)) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, 85);
    encoder.set_sampling_factor(sampling);
    edit(&mut encoder);
    encoder.encode(&scene(1000, 752), 1000, 752, ColorType::Rgb).unwrap();
    bytes
}

/// The most bytes this held at once.
fn took<T>(work: impl FnOnce() -> T) -> u64 {
    let before = MEMORY.current_usage();
    MEMORY.reset_peak_usage();
    let done = work();
    let took = (MEMORY.peak_usage() - before) as u64;
    drop(done);
    took
}

/// That it was said to take what it took, or somewhat more, of which `any` is for one of any size.
fn held(name: &str, any: u64, said: u64, took: u64) {
    assert!(took <= said && said <= took / 2 * 3 + any, "{name} was said to take {said}, and took {took}");
}

#[test]
fn a_jpeg_is_read_in_what_it_is_said_to_take() {
    let (half, full) = (SamplingFactor::F_2_2, SamplingFactor::F_1_1);
    let kinds = [
        ("halved colours", jpeg(half, |_| {})),
        ("whole colours", jpeg(full, |_| {})),
        ("passes", jpeg(half, |jpeg| jpeg.set_progressive(true))),
        ("passes of whole colours", jpeg(full, |jpeg| jpeg.set_progressive(true))),
        ("a colour at a time", jpeg(full, |jpeg| jpeg.set_optimized_huffman_tables(true))),
    ];
    for (name, bytes) in &kinds {
        let jpeg = Jpeg::open(bytes).unwrap();
        for least in [100, 400, 700, 1000] {
            let scale = jpeg.scale(1000, least);
            held(&format!("{name} at {least}"), 1 << 18, jpeg.cost(scale), took(|| Jpeg::read(bytes, scale).unwrap()));
        }
    }
}

/// What the estimate of a copy of any size may be over.
const ANY: u64 = 4 << 20;

/// Makes a copy so wide, at a speed of the encoder, of a picture through which something shows or not, and lets what
/// is said be `any` more than half again of what it takes.
fn copied(width: u32, speed: u8, clear: bool, any: u64) {
    let size = (800, 600);
    let mut full = image::DynamicImage::from(scene(size.0, size.1)).into_rgba8();
    if clear {
        full.pixels_mut().step_by(3).for_each(|pixel| pixel.0[3] = 90);
    }
    let copy = Copy::of(size, width);
    let recipe = Avif { source: model::Hash::of(b""), read: size.0, width, quality: 60.0, speed };
    let said = copy.cost(size, clear);
    let name = format!("a copy {width} wide at speed {speed}, clear: {clear}");
    held(&name, any, said, took(|| copy.encode(&full, &recipe).unwrap()));
}

#[test]
fn a_small_copy_is_made_in_what_it_is_said_to_take() {
    copied(320, 10, false, ANY);
}

#[test]
fn a_large_copy_is_too() {
    copied(800, 10, false, ANY);
}

#[test]
fn a_small_clear_copy_is_too() {
    copied(320, 10, true, ANY);
}

#[test]
fn a_large_clear_copy_is_too() {
    copied(800, 10, true, ANY);
}

/// What shows through is encoded after the colours and takes their room, so nothing more is said for it.
#[test]
fn a_clear_copy_is_said_to_take_no_more_than_it_does() {
    copied(480, 10, true, 0);
}

#[test]
fn a_slower_encoder_takes_no_more() {
    copied(200, 6, false, ANY);
}

#[test]
fn a_slower_encoder_takes_no_more_for_a_clear_copy() {
    copied(200, 6, true, ANY);
}

#[test]
fn a_large_photo_is_read_no_larger_than_its_copies_need() {
    let bytes = jpeg(SamplingFactor::F_2_2, |_| {});
    let photo = Photo::open(&bytes, Media::Jpeg).unwrap();
    assert_eq!([100, 250, 251, 1000].map(|widest| photo.reading(widest).size.0), [125, 250, 375, 1000]);
    let reading = photo.reading(250);
    assert_eq!(photo.decode(&reading, u64::MAX).unwrap().dimensions(), (250, 188));
}
