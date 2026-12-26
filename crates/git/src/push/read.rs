use gix_hash::ObjectId;
use gix_object::bstr::BString;
use gix_ref::FullName;
use winnow::combinator::{alt, opt, preceded, separated};
use winnow::token::{take, take_while};
use winnow::{Parser, Result};

use super::{Able, Change};
use crate::HASH;

/// One line of what a client asks.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    /// A commit whose parents the client does not have either, which is fine: ink needs what the last one holds.
    Shallow,
    /// A ref to move, and on the first line what the client can do.
    Change(Change, Vec<Able>),
}

impl Line {
    /// Reads a line; `None` when it is neither.
    pub fn read(line: &[u8]) -> Option<Self> {
        alt((preceded(b"shallow ", id).map(|_| Self::Shallow), change)).parse(line).ok()
    }
}

/// `<old> <new> <name>`, and after a zero what the client can do.
fn change(from: &mut &[u8]) -> Result<Line> {
    let (old, _, new, _, name) = (id, b' ', id, b' ', name).parse_next(from)?;
    let able = opt(preceded(0, able)).parse_next(from)?.unwrap_or_default();
    Ok(Line::Change(Change { name, old, new }, able))
}

/// An object, or `None` for the one that stands for none.
fn id(from: &mut &[u8]) -> Result<Option<ObjectId>> {
    let id = take(HASH.len_in_hex()).verify_map(|hex: &[u8]| ObjectId::from_hex(hex).ok());
    id.map(|id| (!id.is_null()).then_some(id)).parse_next(from)
}

fn name(from: &mut &[u8]) -> Result<FullName> {
    take_while(1.., |byte| byte != 0).verify_map(|name: &[u8]| BString::from(name).try_into().ok()).parse_next(from)
}

/// Words with a space between them, of which only those ink knows count.
fn able(from: &mut &[u8]) -> Result<Vec<Able>> {
    let word = take_while(0.., |byte| byte != b' ').map(|word| str::from_utf8(word).ok()?.parse().ok());
    let mut words = separated(0.., word, b' ').map(|words: Vec<Option<Able>>| words.into_iter().flatten().collect());
    words.parse_next(from)
}
