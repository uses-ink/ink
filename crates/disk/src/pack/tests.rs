mod again;
mod broken;
mod cut;
mod shape;
mod words;

use std::fs::File;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;

use camino::Utf8PathBuf;
use model::{Artifacts, Codec, Hash, Media, Record, Route};

use super::head::Head;
use super::{Boot, List, Pack, Published, Sight, Span};
use crate::{Error, Squeeze};

const CHEAP: Squeeze = Squeeze { brotli: 1, gzip: 1 };

struct Place {
    _temp: tempfile::TempDir,
    folder: Utf8PathBuf,
}

impl Place {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let folder = Utf8PathBuf::from_path_buf(temp.path().join("site")).unwrap();
        Self { _temp: temp, folder }
    }

    fn pack(&self, boot: &str) -> Pack {
        Pack::open(&self.folder, CHEAP, Some(Boot::named(boot))).unwrap()
    }

    fn site(&self, boot: &str) -> Option<Arc<Published>> {
        Published::open(&self.folder, Some(&Boot::named(boot))).unwrap()
    }

    fn sight(&self) -> Sight {
        Sight::of(&self.folder, Some(&Boot::named("a"))).unwrap().unwrap()
    }

    fn file(&self) -> Utf8PathBuf {
        self.folder.join("pack")
    }

    fn list(&self) -> List {
        Head::list(&File::open(self.file()).unwrap(), None).unwrap().list.unwrap()
    }

    /// What is in the folder.
    fn names(&self) -> Vec<String> {
        let names = std::fs::read_dir(&self.folder).unwrap();
        names.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect()
    }
}

/// A site of these pages, and a font.
fn site(pages: &[(&str, &str)]) -> Artifacts {
    let mut site = Artifacts::within(1 << 30);
    for (route, text) in pages {
        site.put(route.parse().unwrap(), Media::Html, text.as_bytes().to_vec()).unwrap();
    }
    site.keep(Route::file("a.woff2"), Media::Woff2, b"font".to_vec()).unwrap();
    site
}

fn text(site: &Published, route: &str) -> String {
    String::from_utf8(site.read(&route.parse().unwrap()).unwrap()).unwrap()
}

#[test]
fn a_site_is_live_at_once_and_has_its_copies_after() {
    let place = Place::new();
    assert!(place.site("a").is_none());
    let mut pack = place.pack("a");
    assert!(place.site("a").is_none(), "no build ended here");
    pack.take(site(&[("/", "one one one one")])).unwrap();
    let sight = place.sight();
    let live = sight.site().unwrap().unwrap();
    assert_eq!(text(&live, "/"), "one one one one");
    let home = live.get(&Route::home()).unwrap();
    assert!(home.copies.is_empty() && live.stretch(home, Some(Codec::Gzip)).is_none());
    pack.settle(None).unwrap();
    assert!(!sight.current(), "it lists the copies now");
    let settled = place.site("a").unwrap();
    let home = settled.get(&Route::home()).unwrap();
    assert_eq!(home.copies.keys().collect::<Vec<_>>(), [&Codec::Brotli, &Codec::Gzip]);
    let zipped = settled.stretch(home, Some(Codec::Gzip)).unwrap().next(usize::MAX).unwrap();
    let mut plain = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&zipped[..]), &mut plain).unwrap();
    assert_eq!(plain, "one one one one");
    assert!(settled.get(&Route::file("a.woff2")).unwrap().copies.is_empty(), "a font is compressed already");
    assert!(place.sight().current());
}

#[test]
fn only_what_is_new_is_written_and_who_reads_the_old_site_finds_it_whole() {
    for lasting in [false, true] {
        let place = Place::new();
        let mut pack = place.pack("a");
        if lasting {
            pack = pack.lasting();
        }
        pack.take(site(&[("/", "one"), ("/b/", "same"), ("/c/", "gone")])).unwrap();
        pack.settle(None).unwrap();
        let (old, sight, before) = (place.site("a").unwrap(), place.sight(), place.list());
        let length = || std::fs::metadata(place.file()).unwrap().len();
        let held = length();
        pack.take(site(&[("/", "three"), ("/b/", "same")])).unwrap();
        assert!(length() < held + 2000, "the page and the list");
        let (new, after) = (place.site("a").unwrap(), place.list());
        let same: Route = "/b/".parse().unwrap();
        assert_eq!(before.files[&same], after.files[&same], "with its copies");
        assert_eq!((text(&new, "/"), text(&new, "/b/")), ("three".to_owned(), "same".to_owned()));
        assert!(new.get(&"/c/".parse().unwrap()).is_none());
        assert_eq!((text(&old, "/"), text(&old, "/c/")), ("one".to_owned(), "gone".to_owned()));
        assert!(!sight.current() && place.sight().current());
    }
}

#[test]
fn a_site_that_is_the_same_is_not_written() {
    let place = Place::new();
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one")])).unwrap();
    pack.settle(None).unwrap();
    let sight = place.sight();
    pack.take(site(&[("/", "one")])).unwrap();
    pack.settle(None).unwrap();
    assert!(sight.current());
    drop(pack);
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one")])).unwrap();
    assert!(sight.current(), "nor by the next to open it");
}

#[test]
fn an_empty_site_is_one() {
    let place = Place::new();
    place.pack("a").take(Artifacts::within(0)).unwrap();
    assert!(place.site("a").is_some());
}

#[test]
fn a_pack_of_more_that_is_gone_than_there_is_written_anew() {
    let place = Place::new();
    let mut pack = place.pack("a");
    let large = |letter: &str| letter.repeat(700_000);
    let mut readers = Vec::new();
    for letter in ["a", "b", "c", "d", "e"] {
        pack.take(site(&[("/", &large(letter)), ("/b/", "same")])).unwrap();
        readers.push((letter, place.site("a").unwrap()));
        pack.settle(None).unwrap();
        let held = std::fs::metadata(place.file()).unwrap().len();
        assert!(place.names() == ["pack"] && held < 2 * 710_000 + 2 * Pack::SLACK, "{held}");
        let live = place.site("b").unwrap();
        assert!(text(&live, "/") == large(letter) && text(&live, "/b/") == "same", "{letter}");
    }
    for (letter, reader) in readers {
        assert!(text(&reader, "/") == large(letter), "who still reads {letter} finds it");
    }
}

#[test]
fn a_large_file_is_read_a_piece_at_a_time() {
    let place = Place::new();
    place.pack("a").take(site(&[("/", "abcdefg")])).unwrap();
    let live = place.site("a").unwrap();
    let mut whole = live.stretch(live.get(&Route::home()).unwrap(), None).unwrap();
    let pieces: Vec<_> =
        std::iter::from_fn(|| Some(whole.next(3).unwrap()).filter(|piece| !piece.is_empty())).collect();
    assert_eq!(pieces, [&b"abc"[..], b"def", b"g"]);
    File::options().write(true).open(place.file()).unwrap().set_len(50).unwrap();
    assert!(live.read(&Route::home()).is_err(), "never less than there should be");
}

#[test]
fn one_at_a_time_writes_to_a_folder() {
    let place = Place::new();
    let pack = place.pack("a");
    let folder = std::fs::File::open(&place.folder).unwrap();
    assert!(folder.try_lock().is_err());
    drop(pack);
    assert!(folder.try_lock().is_ok());
}
