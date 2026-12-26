//! What a power cut leaves of a pack whose head reached the disk before what it leads to.

use std::fs::File;
use std::os::unix::fs::FileExt as _;

use super::{Boot, CHEAP, Pack, Place, Published, Sight, site, text};

/// Loses what was written after the pack was so long, and keeps the head.
fn lose(place: &Place, from: u64) {
    let pack = File::options().write(true).open(place.file()).unwrap();
    let len = pack.metadata().unwrap().len();
    assert!(len > from, "nothing was written there");
    pack.write_all_at(&vec![0; usize::try_from(len - from).unwrap()], from).unwrap();
}

/// A safe site that says `old`, and after it one that is live but was never safe and says `new`; where that one starts.
fn two(place: &Place) -> u64 {
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "old")])).unwrap();
    pack.settle(None).unwrap();
    let safe = std::fs::metadata(place.file()).unwrap().len();
    pack.take(site(&[("/", "new")])).unwrap();
    safe
}

#[test]
fn the_last_safe_site_is_served_when_what_came_after_it_was_cut_off() {
    let place = Place::new();
    let safe = two(&place);
    lose(&place, safe);
    assert_eq!(text(&place.site("b").unwrap(), "/"), "old");
    assert!(!place.sight().sound(), "nobody would build it again");
}

#[test]
fn the_next_build_goes_on_from_the_safe_site() {
    let place = Place::new();
    let safe = two(&place);
    lose(&place, safe);
    drop(place.pack("b"));
    // The first head is good again, so it is found so no longer.
    assert!(place.list().safe);
    place.pack("b").take(site(&[("/", "newer")])).unwrap();
    assert_eq!(text(&place.site("b").unwrap(), "/"), "newer");
}

#[test]
fn a_site_that_was_never_safe_and_was_cut_off_is_no_site_until_the_next_build() {
    let place = Place::new();
    place.pack("a").take(site(&[("/", "new")])).unwrap();
    lose(&place, 96);
    assert!(Published::open(&place.folder, Some(&Boot::named("b"))).is_err());
    assert!(!place.sight().sound());
    place.pack("b").take(site(&[("/", "again")])).unwrap();
    assert_eq!(text(&place.site("b").unwrap(), "/"), "again");
}

#[test]
fn what_takes_the_place_of_a_pack_is_safe_before_it_does() {
    let place = Place::new();
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "old")])).unwrap();
    pack.settle(None).unwrap();
    drop(pack);
    // Another boot, and nothing safe to go on from: it is built beside the old one.
    std::fs::write(place.file(), b"junk").unwrap();
    place.pack("b").take(site(&[("/", "new")])).unwrap();
    assert!(place.list().safe);
}

#[test]
fn one_from_before_a_start_is_changed_as_of_this_one() {
    let place = Place::new();
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one")])).unwrap();
    pack.settle(None).unwrap();
    drop(pack);
    let mut pack = place.pack("b");
    pack.take(site(&[("/", "two")])).unwrap();
    assert_eq!(text(&place.site("b").unwrap(), "/"), "two", "it is live before it is safe");
    for other in ["a", "c"] {
        assert_eq!(text(&place.site(other).unwrap(), "/"), "one", "the last that was safe");
    }
}

#[test]
fn a_site_is_from_this_run_of_the_system_only_where_that_is_known() {
    let place = Place::new();
    let mut pack = Pack::open(&place.folder, CHEAP, None).unwrap();
    pack.take(site(&[("/", "one")])).unwrap();
    pack.settle(None).unwrap();
    assert!(!Sight::of(&place.folder, None).unwrap().unwrap().since(None));
    drop(pack);
    place.pack("a").take(site(&[("/", "two")])).unwrap();
    let since = |boot: &str| {
        Sight::of(&place.folder, Some(&Boot::named(boot))).unwrap().unwrap().since(Some(&Boot::named(boot)))
    };
    assert!(since("a") && !since("b"));
}
