mod avif;
mod gif;
mod jpeg;
mod png;
mod svg;
mod webp;

use image::metadata::Orientation;
use model::{Media, Problem, Reason};

pub use avif::Avif;
pub use gif::Gif;
pub use jpeg::Jpeg;
pub use png::Png;
pub use svg::Svg;
pub use webp::Webp;

/// A kind of picture file that can hold more than a picture: where and when it was taken, by which camera, the
/// text of an editor, a second image. ink serves pictures without any of it.
///
/// Each kind names the parts it keeps, those that change how the picture looks; whatever else a file holds, today's
/// metadata or next year's, is left behind.
pub trait Container {
    /// The picture with only the parts that show, its pixels untouched. A turned photo keeps the one tag that
    /// says so.
    fn clean(sent: &[u8], turned: Orientation) -> Result<Vec<u8>, Stain>;
}

/// Why a picture could not be cleaned, so ink does not serve it.
#[derive(Debug)]
pub enum Stain {
    /// Its parts cannot be told apart, so nothing can be promised about what is left.
    Broken(Reason),
    /// It holds something ink cannot take out.
    Carries,
}

impl From<Stain> for Problem {
    fn from(stain: Stain) -> Self {
        match stain {
            Stain::Broken(reason) => Self::PictureBroken { reason },
            Stain::Carries => Self::PictureMetadata,
        }
    }
}

impl From<img_parts::Error> for Stain {
    fn from(error: img_parts::Error) -> Self {
        Self::Broken(Reason::of(error))
    }
}

/// The picture less its metadata, by what kind it is.
pub fn clean(sent: &[u8], media: Media, turned: Orientation) -> Result<Vec<u8>, Stain> {
    match media {
        Media::Jpeg => Jpeg::clean(sent, turned),
        Media::Png => Png::clean(sent, turned),
        Media::Webp => Webp::clean(sent, turned),
        Media::Avif => Avif::clean(sent, turned),
        Media::Gif => Gif::clean(sent, turned),
        _ => Err(Stain::Carries),
    }
}

/// An EXIF block that holds an orientation and nothing else; `None` for a picture that is upright.
fn tag(turned: Orientation) -> Option<[u8; 26]> {
    let mut tag = *b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x01\0\0\0\0\0\0\0";
    if let Some(value) = tag.get_mut(18) {
        *value = turned.to_exif();
    }
    (turned != Orientation::NoTransforms).then_some(tag)
}
