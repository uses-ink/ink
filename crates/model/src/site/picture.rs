use std::sync::Arc;

use crate::{Media, Path, Route, Tint};

/// A picture, served as it was sent less its metadata.
#[derive(Debug, Clone)]
pub struct Picture {
    /// Where it is served.
    pub route: Route,
    /// What kind of image it is.
    pub media: Media,
    /// Its bytes, without camera data or editor text.
    pub bytes: Arc<[u8]>,
    /// The file it came from.
    pub source: Path,
    /// Its width and height in pixels, when ink could read them.
    pub size: Option<(u32, u32)>,
    /// The colour of its box until it is there; `None` when the page shows through it, or ink did not decode it.
    pub tint: Option<Tint>,
    /// Smaller copies for narrow screens, narrowest first.
    pub variants: Vec<Variant>,
    /// The JPEG a feed and a link preview show in its place, for mail programs that know no newer kind or in place
    /// of one wider than it is worth; `None` where they show it as it was sent.
    pub mailed: Option<Variant>,
    /// The one that stands in for it when the reader prefers dark, by where that is served.
    pub dark: Option<Route>,
    /// Whether it is under the address of a draft, only for who has that.
    pub shut: bool,
}

impl Picture {
    /// Where a link preview fetches it, and how large it is there: its JPEG when there is one, for a program that
    /// draws previews takes no large file and may know no newer kind.
    #[must_use]
    pub fn linked(&self) -> (&Route, Option<(u32, u32)>) {
        let Some(copy) = self.mailed.as_ref() else { return (&self.route, self.size) };
        let tall = |(width, height): (u32, u32)| {
            let tall = u64::from(height) * u64::from(copy.width) / u64::from(width).max(1);
            (copy.width, u32::try_from(tall).unwrap_or(u32::MAX).max(1))
        };
        (&copy.route, self.size.map(tall))
    }
}

/// A smaller copy of a picture.
#[derive(Debug, Clone)]
pub struct Variant {
    /// Where it is served.
    pub route: Route,
    /// Its width in pixels.
    pub width: u32,
    /// What kind of image it is.
    pub media: Media,
    /// Its bytes.
    pub bytes: Arc<[u8]>,
}
