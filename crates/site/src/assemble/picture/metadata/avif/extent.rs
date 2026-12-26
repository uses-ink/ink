use std::ops::Range;

use mp4_atom::{Atom as _, Iloc};

use super::Stain;

/// Where the bytes of the items of a picture are, so that none beside them goes along.
#[derive(Default)]
pub struct Extents {
    /// In the file.
    file: Vec<Range<u64>>,
    /// In the box `idat`.
    inside: Vec<Range<u64>>,
}

impl Extents {
    /// Reads them from the box that lists them.
    pub fn read(mut body: &[u8]) -> Result<Self, Stain> {
        let mut extents = Self::default();
        for item in Iloc::decode_body(&mut body)?.item_locations {
            let ranges = match item.construction_method {
                0 => &mut extents.file,
                1 => &mut extents.inside,
                // Parts of other items, which draw nothing of their own.
                _ => return Err(Stain::Carries),
            };
            for part in &item.extents {
                // No length is all that follows, whatever that is.
                if part.length == 0 {
                    return Err(Stain::Carries);
                }
                let from = item.base_offset.saturating_add(part.offset);
                ranges.push(from..from.saturating_add(part.length));
            }
        }
        extents.file.sort_by_key(|range| range.start);
        extents.inside.sort_by_key(|range| range.start);
        Ok(extents)
    }

    /// Whether `body`, which starts at `at` of the file, holds nothing beside items but zeros.
    pub fn cover(&self, body: &[u8], at: usize) -> bool {
        Self::all(&self.file, body, at as u64)
    }

    /// The same for the box `idat`.
    pub fn hold(&self, body: &[u8]) -> bool {
        Self::all(&self.inside, body, 0)
    }

    fn all(ranges: &[Range<u64>], body: &[u8], at: u64) -> bool {
        let place = |of: u64| usize::try_from(of.saturating_sub(at)).unwrap_or(usize::MAX).min(body.len());
        let bare = |from: usize, to: usize| body.get(from..to).is_none_or(|gap| gap.iter().all(|&byte| byte == 0));
        let mut done = 0;
        for range in ranges {
            let (from, to) = (place(range.start), place(range.end));
            if from > done && !bare(done, from) {
                return false;
            }
            done = done.max(to);
        }
        bare(done, body.len())
    }
}

#[cfg(test)]
mod tests {
    use super::Extents;

    #[test]
    fn the_box_inside_holds_nothing_beside_its_items() {
        // One item, of four bytes at the third of `idat`.
        let list = b"\x01\0\0\0\x44\0\0\x01\0\x01\0\x01\0\0\0\x01\0\0\0\x02\0\0\0\x04";
        let extents = Extents::read(list).unwrap();
        assert!(extents.hold(b"\0\0item\0"));
        assert!(!extents.hold(b"GPitem") && !extents.hold(b"\0\0itemGPS"));
    }
}
