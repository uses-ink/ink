//! One production of the grammar.

use gix_object::Kind;
use libfuzzer_sys::arbitrary::{self, Arbitrary};

use super::packed::Packed;

/// The commit's files, each with its bytes, and how many entries its trees have.
#[derive(Debug, Default)]
pub struct Held {
    pub files: Vec<(String, Vec<u8>)>,
    pub entries: usize,
}

const NAMES: [&str; 8] = ["a.md", "b", "c.jpg", "d", "_ink.toml", ".git", "..", "e f.md"];
const STARTS: [&[u8]; 3] = [b"Hi.\n", b"version https://git-lfs.github.com/spec/v1\n", b"\0\0\0"];

#[derive(Debug, Arbitrary)]
pub enum Object<'a> {
    /// A file: a start, and so many of a byte.
    Blob {
        start: u8,
        byte: u8,
        length: u16,
        lie: Option<i16>,
    },
    /// A folder of what came before: which, under which name, as what.
    Tree(Vec<(u8, u8, u8)>),
    Commit(u8),
    Delta {
        of: u8,
        ops: Vec<Op<'a>>,
        by_name: bool,
        lies: Lies,
    },
    /// Bytes as they are, as some kind.
    Raw(u8, &'a [u8]),
}

#[derive(Debug, Arbitrary)]
pub enum Op<'a> {
    Copy(u16, u16),
    Insert(&'a [u8]),
}

/// Each off what is said of a delta.
#[derive(Debug, Arbitrary)]
pub struct Lies {
    pub head: Option<i16>,
    pub from: Option<i16>,
    pub result: Option<i16>,
    pub back: Option<i16>,
    /// Ops that are not ones: a copy past the end of the base, or anything.
    pub raw: Option<Vec<u8>>,
}

impl Object<'_> {
    pub fn pack(&self, to: &mut Packed) {
        match self {
            &Self::Blob { start, byte, length, lie } => {
                let mut bytes = STARTS[usize::from(start) % STARTS.len()].to_vec();
                bytes.resize(bytes.len() + usize::from(length) % 8192, byte);
                to.whole(Kind::Blob, &bytes, lie.unwrap_or(0));
            }
            Self::Tree(entries) => to.tree(entries.iter().take(8).map(|&(of, name, mode)| {
                let mode = ["100644", "100755", "40000", "120000", "160000"][usize::from(mode) % 5];
                (mode, NAMES[usize::from(name) % NAMES.len()], usize::from(of))
            })),
            &Self::Commit(tree) => {
                let trees = to.of(Kind::Tree);
                if let Some(&tree) = trees.get(usize::from(tree) % trees.len().max(1)) {
                    to.commit(&[tree]);
                }
            }
            Self::Delta { of, ops, by_name, lies } => to.delta(usize::from(*of), ops, *by_name, lies),
            &Self::Raw(kind, bytes) => {
                let kind = [Kind::Commit, Kind::Tree, Kind::Blob, Kind::Tag][usize::from(kind) % 4];
                // What is in it is not known here, so the pack is not said to be right.
                to.sound &= kind == Kind::Blob;
                to.whole(kind, bytes, 0);
            }
        }
    }
}
