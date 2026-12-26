use model::Coded as _;
use std::convert::Infallible;

use model::Hash;

use super::{Disk, Store};
use crate::key::{Key, Space};
use crate::recipe::{Avif, Encoders, Mean, Unread};
use crate::shelf::Shelf;

mod sweep;

fn avif(width: u32) -> Avif {
    Avif { source: Hash::of(b"canal"), read: 64, width, quality: 50.0, speed: 10 }
}

fn shelf<S>(store: S) -> Shelf<S> {
    Shelf::new(store, Space::Public)
}

fn fetch<S: Store>(shelf: &Shelf<S>, recipe: &Avif) -> Vec<u8> {
    shelf.fetch(recipe, || Ok::<_, Infallible>(format!("avif {}", recipe.width).into_bytes())).unwrap().to_vec()
}

fn codes<S>(shelf: &Shelf<S>) -> Vec<&'static str> {
    shelf.troubles().iter().map(|error| error.code()).collect()
}

struct Folder(tempfile::TempDir);

impl Folder {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    /// The store in it, as another process would open it.
    fn open(&self) -> Shelf<Disk> {
        shelf(Disk::new(camino::Utf8Path::from_path(self.0.path()).unwrap()))
    }
}

#[test]
fn every_field_of_a_recipe_and_its_space_change_the_key() {
    let first = Key::of(&Space::Public, &avif(16));
    assert_ne!(first, Key::of(&Space::Public, &avif(32)));
    assert_ne!(first, Key::of(&Space::Public, &Avif { read: 65, ..avif(16) }));
    assert_ne!(first, Key::of(&Space::Public, &Avif { quality: 51.0, ..avif(16) }));
    assert_ne!(first, Key::of(&Space::Public, &Avif { speed: 9, ..avif(16) }));
    assert_ne!(first, Key::of(&Space::Own("wren".to_owned()), &avif(16)));
    let mean = |source: &[u8], read| Key::of(&Space::Public, &Mean { source: Hash::of(source), read });
    assert_ne!(mean(b"canal", 64), mean(b"goat", 64));
    assert_ne!(mean(b"canal", 64), mean(b"canal", 32));
    // What was said of one picture is not said of another.
    let unread = |source: &[u8], memory| Key::of(&Space::Public, &Unread { source: Hash::of(source), memory });
    assert_ne!(unread(b"canal", 64), unread(b"goat", 64));
    assert_ne!(unread(b"canal", 64), unread(b"canal", 32));
}

#[test]
fn encoders_are_told_apart_by_every_name_and_version() {
    let digests =
        [[("ravif", "1.0")], [("ravif", "1.1")], [("image", "1.0")]].map(|crates| Encoders::digest(&crates.into()));
    assert!(digests.iter().all(|digest| digest.len() == 16));
    assert_eq!(digests.iter().collect::<std::collections::BTreeSet<_>>().len(), 3);
}

fn makes_once<S: Store>(shelf: &Shelf<S>) {
    assert_eq!(fetch(shelf, &avif(16)), b"avif 16");
    assert_eq!(fetch(shelf, &avif(16)), b"avif 16");
    assert_eq!(shelf.made(), 1);
    assert_eq!(fetch(shelf, &avif(32)), b"avif 32");
    assert_eq!((shelf.made(), codes(shelf)), (2, Vec::new()));
}

#[test]
fn both_stores_make_an_object_once() {
    makes_once(&Shelf::default());
    makes_once(&Folder::new().open());
}

#[test]
fn a_disk_store_outlives_its_process_and_makes_a_damaged_object_again() {
    let folder = Folder::new();
    fetch(&folder.open(), &avif(16));
    let again = folder.open();
    fetch(&again, &avif(16));
    assert_eq!(again.made(), 0, "a second process reads what the first made");
    let object = again.store().path(&Key::of(&Space::Public, &avif(16)));
    let mut bytes = std::fs::read(&object).unwrap();
    bytes[0] ^= 1;
    for damaged in [bytes.as_slice(), b"short"] {
        std::fs::write(&object, damaged).unwrap();
        let shelf = folder.open();
        assert_eq!(fetch(&shelf, &avif(16)), b"avif 16");
        assert_eq!((shelf.made(), codes(&shelf)), (1, vec!["store.damaged"]));
    }
}

#[test]
fn a_store_that_never_said_what_it_holds_is_looked_at() {
    let folder = Folder::new();
    fetch(&folder.open(), &avif(16));
    let lock = folder.0.path().join("v1/lock");
    std::fs::write(&lock, "").unwrap();
    fetch(&folder.open(), &avif(32));
    assert_eq!(std::fs::metadata(&lock).unwrap().len(), 0, "what it says would be too little");
    assert_eq!(folder.open().store().sweep(0).unwrap().objects, 2);
}

#[test]
fn a_store_that_cannot_write_still_gives_the_bytes_and_says_why() {
    let folder = Folder::new();
    let file = camino::Utf8PathBuf::from_path_buf(folder.0.path().join("not-a-folder")).unwrap();
    std::fs::write(&file, "x").unwrap();
    let shelf = shelf(Disk::new(file));
    assert_eq!(fetch(&shelf, &avif(16)), b"avif 16");
    // Windows says of a path under a file that it is not there, which is nothing to tell of.
    let told: &[&str] = if cfg!(windows) { &["store.write"] } else { &["store.read", "store.write"] };
    assert_eq!(codes(&shelf), told);
    assert!(shelf.troubles().is_empty(), "each is told once");
}
