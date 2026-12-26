//! An object told as what changes on an earlier one, which may be told that way itself.

use gix_object::Kind;

use super::super::object::{Lies, Op};
use super::{HEAD, Packed};

impl Packed {
    /// Adds one that says so of the object at `of`, with what it says off as `lies` has it.
    pub fn delta(&mut self, of: usize, ops: &[Op<'_>], by_name: bool, lies: &Lies) {
        if self.all.is_empty() {
            return;
        }
        let earlier = &self.all[of % self.all.len()];
        let (kind, from, from_id, from_at, to) =
            (earlier.kind, earlier.bytes.clone(), earlier.id, earlier.at, earlier.to.clone());
        let (mut made, mut coded) = (Vec::new(), Vec::new());
        for op in ops.iter().take(8) {
            match *op {
                Op::Copy(start, length) if !from.is_empty() => {
                    let start = usize::from(start) % from.len();
                    let length = (usize::from(length) % (from.len() - start)) + 1;
                    made.extend_from_slice(&from[start..start + length]);
                    coded.push(0x80 | 0x7f);
                    coded.extend_from_slice(&u32::try_from(start).unwrap().to_le_bytes());
                    coded.extend_from_slice(&u32::try_from(length).unwrap().to_le_bytes()[..3]);
                }
                Op::Copy(..) | Op::Insert([]) => {}
                Op::Insert(bytes) => {
                    for part in bytes.chunks(127) {
                        coded.push(u8::try_from(part.len()).unwrap());
                        coded.extend_from_slice(part);
                        made.extend_from_slice(part);
                    }
                }
            }
        }
        if let Some(raw) = &lies.raw {
            coded.extend_from_slice(raw);
        }
        let told = |size: usize, lie: Option<i16>| size.saturating_add_signed(lie.unwrap_or(0).into());
        let mut told_as = Vec::new();
        for mut size in [told(from.len(), lies.from), told(made.len(), lies.result)] {
            while size > 0x7f {
                told_as.push(u8::try_from(size & 0x7f).unwrap() | 0x80);
                size >>= 7;
            }
            told_as.push(u8::try_from(size).unwrap());
        }
        told_as.extend(coded);
        let at = HEAD + self.body.len();
        self.head(if by_name { 7 } else { 6 }, told(told_as.len(), lies.head));
        if by_name {
            self.body.extend_from_slice(from_id.as_slice());
        } else {
            let mut back = told(at - from_at, lies.back);
            let mut encoded = vec![u8::try_from(back & 0x7f).unwrap()];
            back >>= 7;
            while back > 0 {
                back -= 1;
                encoded.push(0x80 | u8::try_from(back & 0x7f).unwrap());
                back >>= 7;
            }
            encoded.reverse();
            self.body.extend(encoded);
        }
        self.deflate(&told_as);
        let wrong = lies.head.unwrap_or(0) != 0
            || lies.from.unwrap_or(0) != 0
            || lies.result.unwrap_or(0) != 0
            || (!by_name && lies.back.unwrap_or(0) != 0)
            || lies.raw.as_ref().is_some_and(|raw| !raw.is_empty());
        // What a changed tree or commit points to is not followed here.
        self.sound &= !wrong && (kind == Kind::Blob || made == from);
        let to = if made == from { to } else { Vec::new() };
        self.keep(kind, made, at, to);
    }
}
