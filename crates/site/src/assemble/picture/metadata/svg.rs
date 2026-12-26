mod ready;

use std::io;

use image::metadata::Orientation;
use model::{Media, Reason};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use svg_hush::Filter;
use svg_hush::data_url_filter::DataUrlFilterResult;

use super::Stain;
use crate::assemble::picture::photo::Photo;
use crate::assemble::picture::sniff::sniff;
use ready::Ready;

/// SVG: XML that may hold script, links to other sites, and what an editor knows of its user, such as the
/// folder a drawing was saved in. `svg-hush` writes it again with only the parts that draw, and
/// its title and description, which screen readers say.
pub struct Svg;

impl Svg {
    /// The drawing cleaned, and the first of its elements that is not in it any more, if any.
    pub fn drawn(sent: &[u8]) -> Result<(Vec<u8>, Option<String>), Stain> {
        let ready = Ready::of(sent)?;
        let sent = ready.bytes.as_slice();
        let mut filter = Filter::new();
        filter.set_data_url_filter(|url| {
            let photo = url.decode_to_vec().ok().and_then(|(bytes, _)| Self::photo(&bytes));
            photo.map_or(DataUrlFilterResult::Drop, |(media, bytes)| DataUrlFilterResult::Rewrite {
                mime_type: media.to_string(),
                data: bytes,
            })
        });
        let mut clean = Bound { bytes: Vec::with_capacity(sent.len()), most: sent.len().saturating_mul(Self::GROWTH) };
        filter.filter(sent, &mut clean).map_err(|error| {
            let nameless = Self::root(sent).is_some_and(|root| matches!(root.try_get_attribute("xmlns"), Ok(None)));
            Stain::Broken(if nameless { Reason::of(Self::NAMELESS) } else { Reason::of(error) })
        })?;
        let clean = Ready::whole(clean.bytes)?;
        let lost = ready.lost(&clean);
        Ok((clean, lost))
    }
}

/// What a drawing is written into. The document may name a text once and use it ten thousand times, and written out
/// that is another file than the one that was sent.
struct Bound {
    bytes: Vec<u8>,
    most: usize,
}

impl io::Write for Bound {
    fn write(&mut self, more: &[u8]) -> io::Result<usize> {
        if self.bytes.len().saturating_add(more.len()) > self.most {
            return Err(io::Error::other("its entities stand for far more than was sent"));
        }
        self.bytes.extend_from_slice(more);
        Ok(more.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Svg {
    /// How many times longer a drawing may get by being written again: `&quot;` is the longest way to write a character.
    const GROWTH: usize = "&quot;".len();

    /// What is wrong with a drawing no browser takes for one.
    const NAMELESS: &str = "its svg element needs xmlns=\"http://www.w3.org/2000/svg\"";

    /// The element all others are in.
    fn root(text: &[u8]) -> Option<BytesStart<'static>> {
        let mut reader = Reader::from_reader(text);
        loop {
            match reader.read_event_into(&mut Vec::new()).ok()? {
                Event::Start(root) | Event::Empty(root) => return Some(root.into_owned()),
                Event::Eof => return None,
                _ => {}
            }
        }
    }

    /// The size a drawing says it has, in whole pixels; `None` when it only has a shape, or another unit.
    pub fn size(clean: &[u8]) -> Option<(u32, u32)> {
        let root = Self::root(clean)?;
        let side = |name: &str| {
            let value = root.try_get_attribute(name).ok()??;
            value.value.parse().ok()
        };
        Some((side("width")?, side("height")?))
    }

    /// A photo inside a drawing, cleaned like one sent on its own; a drawing in a drawing is none.
    fn photo(sent: &[u8]) -> Option<(Media, Vec<u8>)> {
        let media = sniff(sent).filter(|media| *media != Media::Svg)?;
        let turned = match media {
            Media::Avif => Orientation::NoTransforms,
            _ => Photo::open(sent, media).ok()?.turned,
        };
        Some((media, super::clean(sent, media, turned).ok()?))
    }
}
