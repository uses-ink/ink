//! A pack as it grows, with a plain model of what each object in it is.

use std::io::Write as _;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use gix_hash::ObjectId;
use gix_object::Kind;

use super::object::Held;

const HASH: gix_hash::Kind = gix_hash::Kind::Sha1;
/// What is before the first object.
pub const HEAD: usize = 12;

pub struct One {
    kind: Kind,
    bytes: Vec<u8>,
    id: ObjectId,
    at: usize,
    /// Of a tree and a commit that the grammar made: what each points to.
    to: Vec<(&'static str, &'static str, usize)>,
}

#[path = "delta.rs"]
mod delta;

pub struct Packed {
    all: Vec<One>,
    body: Vec<u8>,
    pub sound: bool,
}

impl Packed {
    pub fn new() -> Self {
        Self { all: Vec::new(), body: Vec::new(), sound: true }
    }

    fn head(&mut self, number: u8, mut size: usize) {
        let mut byte = number << 4 | u8::try_from(size & 15).unwrap();
        size >>= 4;
        while size > 0 {
            self.body.push(byte | 0x80);
            byte = u8::try_from(size & 0x7f).unwrap();
            size >>= 7;
        }
        self.body.push(byte);
    }

    fn deflate(&mut self, bytes: &[u8]) {
        let mut packed = ZlibEncoder::new(&mut self.body, Compression::fast());
        packed.write_all(bytes).unwrap();
        packed.finish().unwrap();
    }

    fn number(kind: Kind) -> u8 {
        match kind {
            Kind::Commit => 1,
            Kind::Tree => 2,
            Kind::Blob => 3,
            Kind::Tag => 4,
        }
    }

    fn keep(&mut self, kind: Kind, bytes: Vec<u8>, at: usize, to: Vec<(&'static str, &'static str, usize)>) {
        let id = gix_object::compute_hash(HASH, kind, &bytes).unwrap();
        self.all.push(One { kind, bytes, id, at, to });
    }

    /// An object that is all there, whose size is said `lie` off.
    pub fn whole(&mut self, kind: Kind, bytes: &[u8], lie: i16) {
        let at = HEAD + self.body.len();
        self.sound &= lie == 0;
        self.head(Self::number(kind), bytes.len().saturating_add_signed(lie.into()));
        self.deflate(bytes);
        self.keep(kind, bytes.to_vec(), at, Vec::new());
    }

    /// A tree of objects there are, told by their place modulo their number.
    pub fn tree(&mut self, entries: impl Iterator<Item = (&'static str, &'static str, usize)>) {
        if self.all.is_empty() {
            return;
        }
        let to: Vec<_> = entries.map(|(mode, name, of)| (mode, name, of % self.all.len())).collect();
        let entry = |&(mode, name, of): &(&str, &str, usize)| {
            [mode.as_bytes(), b" ", name.as_bytes(), b"\0", self.all[of].id.as_slice()].concat()
        };
        let bytes: Vec<u8> = to.iter().flat_map(entry).collect();
        self.whole(Kind::Tree, &bytes, 0);
        self.all.last_mut().unwrap().to = to;
    }

    /// A commit of the first tree given, or of an empty one.
    pub fn commit(&mut self, trees: &[usize]) {
        let tree = trees.first().copied().unwrap_or_else(|| {
            self.whole(Kind::Tree, b"", 0);
            self.all.len() - 1
        });
        let text = format!("tree {}\nauthor w <w> 0 +0000\ncommitter w <w> 0 +0000\n\nhi\n", self.all[tree].id);
        self.whole(Kind::Commit, text.as_bytes(), 0);
        self.all.last_mut().unwrap().to = vec![("40000", "", tree)];
    }

    pub fn of(&self, kind: Kind) -> Vec<usize> {
        (0..self.all.len()).filter(|&at| self.all[at].kind == kind).collect()
    }

    pub fn commits(&self) -> Vec<usize> {
        self.of(Kind::Commit)
    }

    pub fn kind(&self, at: usize) -> Kind {
        self.all[at].kind
    }

    pub fn id(&self, at: usize) -> ObjectId {
        self.all[at].id
    }

    pub fn count(&self) -> usize {
        self.all.len()
    }

    /// What a commit holds, if all it points to is what it says; stops counting far past what a push may.
    pub fn held(&self, commit: usize) -> Option<Held> {
        let [(_, _, top)] = *self.all[commit].to else { return None };
        let mut held = Held::default();
        let mut left = vec![(String::new(), top)];
        while let Some((above, tree)) = left.pop() {
            if self.all[tree].kind != Kind::Tree || (self.all[tree].to.is_empty() && !self.all[tree].bytes.is_empty()) {
                return None;
            }
            for &(mode, name, of) in &self.all[tree].to {
                held.entries += 1;
                if held.entries > 4096 {
                    return None;
                }
                let name = format!("{above}{name}");
                match mode {
                    "40000" => left.push((format!("{name}/"), of)),
                    "100644" | "100755" if self.all[of].kind == Kind::Blob => {
                        held.files.push((name, self.all[of].bytes.clone()));
                    }
                    "100644" | "100755" => return None,
                    _ => {}
                }
            }
        }
        Some(held)
    }

    pub fn end(&self, count: u32) -> Vec<u8> {
        let mut pack = [b"PACK", &2_u32.to_be_bytes()[..], &count.to_be_bytes(), &self.body].concat();
        let mut hasher = gix_hash::hasher(HASH);
        hasher.update(&pack);
        pack.extend_from_slice(hasher.try_finalize().unwrap().as_slice());
        pack
    }
}
