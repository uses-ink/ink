mod extent;

use extent::Extents;
use image::metadata::Orientation;
use model::Reason;
use mp4_atom::{Atom, Decode, FourCC, Header, Iinf, Iloc};

use super::{Container, Stain};

/// AVIF: boxes in boxes, the items of the picture listed in one of them. Its items point into the file by
/// offset, so taking one out means writing the file again; one that holds more than a picture is refused.
pub struct Avif;

/// The boxes of a still picture.
const FILE: [&[u8; 4]; 3] = [b"ftyp", b"meta", b"mdat"];
/// What says how the items of a picture fit together.
const META: [&[u8; 4]; 8] = [b"hdlr", b"pitm", b"iloc", b"iinf", b"iprp", b"iref", b"idat", b"grpl"];
/// The properties of items, and which item has which.
const PROPERTIES: [&[u8; 4]; 2] = [b"ipco", b"ipma"];
/// Properties that say how to draw: size, depth, colour, codec, turning, layers and light.
const DRAWING: [&[u8; 4]; 21] = [
    b"ispe", b"pixi", b"av1C", b"colr", b"pasp", b"clap", b"irot", b"imir", b"iscl", b"auxC", b"clli", b"mdcv",
    b"cclv", b"amve", b"ndwt", b"reve", b"a1op", b"a1lx", b"lsel", b"rloc", b"tmap",
];
/// Items that draw: a coded picture, and the ways to put several together.
const ITEMS: [&[u8; 4]; 4] = [b"av01", b"grid", b"iovl", b"tmap"];

/// A box: what it is called, what it holds, and where that starts.
struct Part<'a> {
    kind: FourCC,
    body: &'a [u8],
    at: usize,
}

impl Container for Avif {
    /// AVIF turns a picture with a property of its own, so `turned` has nothing to add.
    fn clean(sent: &[u8], _turned: Orientation) -> Result<Vec<u8>, Stain> {
        let (mut extents, mut coded) = (Extents::default(), Vec::new());
        for Part { kind, body, at } in Self::boxes(sent)? {
            Self::only(&FILE, kind, body)?;
            if kind == FourCC::new(b"meta") {
                let inside = body.get(4..).ok_or(mp4_atom::Error::OutOfBounds)?;
                let mut near = Vec::new();
                for Part { kind, body, .. } in Self::boxes(inside)? {
                    Self::only(&META, kind, body)?;
                    if kind == Iinf::KIND {
                        Self::items(body)?;
                    } else if kind == FourCC::new(b"iprp") {
                        Self::properties(body)?;
                    } else if kind == Iloc::KIND {
                        extents = Extents::read(body)?;
                    } else if kind == FourCC::new(b"idat") {
                        near.push(body);
                    }
                }
                if !near.into_iter().all(|body| extents.hold(body)) {
                    return Err(Stain::Carries);
                }
            } else if kind == FourCC::new(b"mdat") {
                coded.push((body, at));
            }
        }
        // The list of items may come after what it lists.
        let covered = coded.into_iter().all(|(body, at)| extents.cover(body, at));
        if covered { Ok(sent.to_vec()) } else { Err(Stain::Carries) }
    }
}

impl Avif {
    /// The boxes side by side in `bytes`, all of them.
    fn boxes(mut bytes: &[u8]) -> Result<Vec<Part<'_>>, Stain> {
        let whole = bytes.len();
        let mut boxes = Vec::new();
        while !bytes.is_empty() {
            let header = Header::decode(&mut bytes)?;
            let at = whole - bytes.len();
            let size = header.size.unwrap_or(bytes.len());
            let (body, rest) = bytes.split_at_checked(size).ok_or(mp4_atom::Error::OutOfBounds)?;
            boxes.push(Part { kind: header.kind, body, at });
            bytes = rest;
        }
        Ok(boxes)
    }

    /// Refuses a box that is not in `kept`, unless it is empty space.
    fn only(kept: &[&[u8; 4]], kind: FourCC, body: &[u8]) -> Result<(), Stain> {
        let space = kind == FourCC::new(b"free") && body.iter().all(|&byte| byte == 0);
        if space || kept.iter().any(|kept| FourCC::new(kept) == kind) { Ok(()) } else { Err(Stain::Carries) }
    }

    /// Refuses a property that says nothing of how to draw.
    fn properties(body: &[u8]) -> Result<(), Stain> {
        for Part { kind, body, .. } in Self::boxes(body)? {
            Self::only(&PROPERTIES, kind, body)?;
            if kind == FourCC::new(b"ipco") {
                Self::boxes(body)?
                    .into_iter()
                    .try_for_each(|Part { kind, body, .. }| Self::only(&DRAWING, kind, body))?;
            }
        }
        Ok(())
    }

    /// Refuses a list with an item that does not draw: `Exif`, or the `mime` of XMP.
    fn items(mut body: &[u8]) -> Result<(), Stain> {
        let list = Iinf::decode_body(&mut body)?;
        let draws = |kind: FourCC| ITEMS.iter().any(|item| FourCC::new(item) == kind);
        let all = list.item_infos.iter().all(|item| item.item_type.is_some_and(draws));
        if all { Ok(()) } else { Err(Stain::Carries) }
    }
}

impl From<mp4_atom::Error> for Stain {
    fn from(error: mp4_atom::Error) -> Self {
        Self::Broken(Reason::of(error))
    }
}
