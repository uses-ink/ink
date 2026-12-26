use image::metadata::Orientation;
use img_parts::jpeg::markers;
use model::Reason;

use super::{Container, Stain, tag};

/// JPEG: segments that start with a marker, the picture itself in one or more scans between them. No crate gives
/// the segments between scans, where a comment can hide, so ink walks the file itself.
pub struct Jpeg;

/// One step through a file: a segment and the scan after it, when it opens one.
struct Segment<'a> {
    marker: u8,
    bytes: &'a [u8],
    scan: &'a [u8],
}

struct Walk<'a>(&'a [u8]);

impl Container for Jpeg {
    fn clean(sent: &[u8], turned: Orientation) -> Result<Vec<u8>, Stain> {
        let broken = || Stain::Broken(Reason::of("the jpeg ends too early"));
        let start = [markers::P, markers::SOI];
        let mut walk = Walk(sent.strip_prefix(&start).ok_or_else(broken)?);
        let mut clean = start.to_vec();
        if let Some(tag) = tag(turned) {
            Self::put(&mut clean, markers::APP1, &[b"Exif\0\0", tag.as_slice()].concat());
        }
        let mut framed = false;
        loop {
            let segment = walk.next().ok_or_else(broken)?;
            // A picture has one frame: another is one appended to it, which begins where this one should end.
            if segment.marker == markers::EOI || (framed && segment.frames()) {
                // What phones append after the end, a second picture or a video, is not looked at.
                clean.extend([markers::P, markers::EOI]);
                return Ok(clean);
            }
            framed |= segment.frames();
            if let Some(bytes) = segment.kept() {
                Self::put(&mut clean, segment.marker, &bytes);
                clean.extend(segment.scan);
            }
        }
    }
}

impl Jpeg {
    fn put(clean: &mut Vec<u8>, marker: u8, bytes: &[u8]) {
        clean.extend([markers::P, marker]);
        // A segment came with its length in two bytes, and ink only makes them shorter.
        clean.extend(u16::try_from(bytes.len() + 2).unwrap_or(u16::MAX).to_be_bytes());
        clean.extend(bytes);
    }
}

impl Segment<'_> {
    /// How long a JFIF header is without the preview it may hold, whose size is its last two bytes.
    const JFIF: usize = 14;
    /// How long Adobe's segment is: the colour transform is its last byte.
    const ADOBE: usize = 12;

    /// Whether it opens a frame: the markers for tables and the reserved one stand among those that do.
    fn frames(&self) -> bool {
        matches!(self.marker, markers::SOF0..=markers::SOF15)
            && !matches!(self.marker, markers::DHT | markers::JPG | markers::DAC)
    }

    /// What of it the picture needs, if anything.
    fn kept(&self) -> Option<Vec<u8>> {
        let head = |length: usize| self.bytes.get(..length).map(<[u8]>::to_vec);
        match self.marker {
            // Frames, tables and scans: how to read the pixels.
            markers::SOF0..=markers::SOF15 | markers::SOS..=markers::EXP => Some(self.bytes.to_vec()),
            markers::APP0 if self.bytes.starts_with(b"JFIF\0") => {
                let mut jfif = head(Self::JFIF)?;
                jfif.iter_mut().skip(Self::JFIF - 2).for_each(|side| *side = 0);
                Some(jfif)
            }
            markers::APP2 if self.bytes.starts_with(b"ICC_PROFILE\0") => Some(self.bytes.to_vec()),
            markers::APP14 if self.bytes.starts_with(b"Adobe") => head(Self::ADOBE),
            _ => None,
        }
    }
}

impl<'a> Walk<'a> {
    /// A marker of arithmetic coding that stands alone.
    const TEM: u8 = 0x01;

    /// The next segment, past any stray bytes before it; `None` when the file ends first.
    fn next(&mut self) -> Option<Segment<'a>> {
        loop {
            let at = self.0.iter().position(|&byte| byte == markers::P)?;
            let from = self.0.get(at..)?;
            let fill = from.iter().take_while(|&&byte| byte == markers::P).count();
            let (&marker, rest) = from.get(fill..)?.split_first()?;
            self.0 = rest;
            match marker {
                markers::EOI => return Some(Segment { marker, bytes: &[], scan: &[] }),
                // Markers that stand alone, and a stuffed byte: nothing follows them.
                markers::Z | Self::TEM | markers::RST0..=markers::RST7 | markers::SOI => {}
                _ => {
                    let (length, rest) = rest.split_first_chunk::<2>()?;
                    let length = usize::from(u16::from_be_bytes(*length)).checked_sub(2)?;
                    let (bytes, rest) = rest.split_at_checked(length)?;
                    let ends = if marker == markers::SOS { Self::scan(rest) } else { 0 };
                    let (scan, rest) = rest.split_at_checked(ends)?;
                    self.0 = rest;
                    return Some(Segment { marker, bytes, scan });
                }
            }
        }
    }

    /// How long a scan is: up to the first marker that is no restart.
    fn scan(bytes: &[u8]) -> usize {
        let ends = |pair: &[u8]| matches!(pair, [markers::P, next] if !matches!(*next, markers::Z | markers::RST0..=markers::RST7));
        bytes.windows(2).position(ends).unwrap_or(bytes.len())
    }
}
