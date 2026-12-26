//! Packs put together by hand.

use std::io::Write as _;

use camino::Utf8PathBuf;
use flate2::Compression;
use flate2::write::ZlibEncoder;
use gix_hash::ObjectId;
use gix_object::Kind;
use ink_git::Unpack;

const HASH: gix_hash::Kind = gix_hash::Kind::Sha1;

/// A pack put together by hand.
#[derive(Default)]
pub struct Pack {
    pub count: u32,
    pub body: Vec<u8>,
}

impl Pack {
    /// Adds an object that says it has so many bytes more than it does.
    pub fn lies(&mut self, kind: Kind, bytes: &[u8], more: usize) -> ObjectId {
        let number = match kind {
            Kind::Commit => 1,
            Kind::Tree => 2,
            Kind::Blob => 3,
            Kind::Tag => 4,
        };
        let mut left = bytes.len() + more;
        let mut head = number << 4 | u8::try_from(left & 15).unwrap();
        left >>= 4;
        while left > 0 {
            self.body.push(head | 0x80);
            head = u8::try_from(left & 0x7f).unwrap();
            left >>= 7;
        }
        self.body.push(head);
        let mut packed = ZlibEncoder::new(&mut self.body, Compression::fast());
        packed.write_all(bytes).unwrap();
        packed.finish().unwrap();
        self.count += 1;
        gix_object::compute_hash(HASH, kind, bytes).unwrap()
    }

    pub fn add(&mut self, kind: Kind, bytes: &[u8]) -> ObjectId {
        self.lies(kind, bytes, 0)
    }

    pub fn tree(&mut self, entries: &[(&str, &str, ObjectId)]) -> ObjectId {
        let entry = |(mode, name, id): &(&str, &str, ObjectId)| {
            [mode.as_bytes(), b" ", name.as_bytes(), b"\0", id.as_slice()].concat()
        };
        self.add(Kind::Tree, &entries.iter().flat_map(entry).collect::<Vec<_>>())
    }

    pub fn commit(&mut self, tree: ObjectId) -> ObjectId {
        let text = format!("tree {tree}\nauthor w <w> 0 +0000\ncommitter w <w> 0 +0000\n\nhi\n");
        self.add(Kind::Commit, text.as_bytes())
    }

    /// Adds a file once more, told as a change of nothing to itself, which no git does.
    pub fn itself(&mut self, id: ObjectId, bytes: &[u8]) {
        let length = u8::try_from(bytes.len()).unwrap();
        // How long it was and is, and a copy of all of it.
        let change = [length, length, 0x90, length];
        self.body.push(7 << 4 | u8::try_from(change.len()).unwrap());
        self.body.extend_from_slice(id.as_slice());
        let mut packed = ZlibEncoder::new(&mut self.body, Compression::fast());
        packed.write_all(&change).unwrap();
        packed.finish().unwrap();
        self.count += 1;
    }

    pub fn end(&self) -> Vec<u8> {
        let mut pack = [b"PACK", &2_u32.to_be_bytes()[..], &self.count.to_be_bytes(), &self.body].concat();
        let mut hasher = gix_hash::hasher(HASH);
        hasher.update(&pack);
        pack.extend_from_slice(hasher.try_finalize().unwrap().as_slice());
        pack
    }
}

/// What is said of a pack whose last commit is `tip`.
pub fn read(pack: &[u8], tip: ObjectId) -> String {
    let temp = tempfile::tempdir().unwrap();
    let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
    for folder in ["objects/pack", "incoming/pack"] {
        std::fs::create_dir_all(at(folder)).unwrap();
    }
    let (objects, incoming) = (at("objects"), at("incoming"));
    let unpack = Unpack { objects, incoming, tip, old: None, files: 50, file_bytes: 1000 };
    let mut said = Vec::new();
    unpack.run(&mut &*pack, &mut said).unwrap();
    String::from_utf8(said).unwrap()
}
