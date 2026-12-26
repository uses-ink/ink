//! What was cut off, spoiled or taken away.

use super::*;

#[test]
fn one_that_was_taken_away_is_never_said_to_be_live() {
    let place = Place::new();
    let mut pack = place.pack("a").lasting();
    pack.take(site(&[("/", "one")])).unwrap();
    std::fs::remove_dir_all(&place.folder).unwrap();
    pack.take(site(&[("/", "one")])).unwrap_err();
    std::fs::create_dir(&place.folder).unwrap();
    std::fs::write(place.file(), "another").unwrap();
    pack.take(site(&[("/", "two")])).unwrap_err();
    pack.settle(None).unwrap_err();
    assert_eq!(std::fs::read(place.file()).unwrap(), b"another");
}

#[test]
fn what_was_not_safe_on_the_disk_is_worth_nothing_after_a_start() {
    let place = Place::new();
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one")])).unwrap();
    assert!(place.site("a").is_some());
    assert!(place.site("b").is_none(), "the pack may be full of holes");
    pack.settle(None).unwrap();
    assert!(place.site("b").is_some());
    pack.take(site(&[("/", "two")])).unwrap();
    drop(pack);
    assert!(place.site("b").is_none());
    // As a power cut may leave it.
    std::fs::write(place.file(), [0; 999]).unwrap();
    let mut pack = place.pack("b");
    pack.take(site(&[("/", "two")])).unwrap();
    assert_eq!(text(&place.site("b").unwrap(), "/"), "two");
    pack.settle(None).unwrap();
    assert_eq!(place.names(), ["pack"], "the one with holes is gone");
    assert_eq!(text(&place.site("c").unwrap(), "/"), "two");
}

#[test]
fn what_a_build_that_was_stopped_left_is_not_in_the_way() {
    let place = Place::new();
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one")])).unwrap();
    pack.settle(None).unwrap();
    drop(pack);
    File::options().append(true).open(place.file()).unwrap().write_all(b"half a fi").unwrap();
    std::fs::write(place.folder.join("pack.next"), "half").unwrap();
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one"), ("/b/", "two")])).unwrap();
    pack.settle(None).unwrap();
    let live = place.site("a").unwrap();
    assert_eq!((text(&live, "/"), text(&live, "/b/")), ("one".to_owned(), "two".to_owned()));
}

#[test]
fn a_list_that_is_none_or_was_made_in_another_way_is_started_over() {
    let place = Place::new();
    for spoil in [
        |place: &Place| std::fs::write(place.file(), "mine").unwrap(),
        |place: &Place| std::fs::remove_file(place.file()).unwrap(),
        |place: &Place| {
            let dear = Squeeze { gzip: 2, ..CHEAP };
            let mut pack = Pack::open(&place.folder, dear, Some(Boot::named("a"))).unwrap();
            pack.take(site(&[("/", "one")])).unwrap();
        },
    ] {
        let mut pack = place.pack("a");
        pack.take(site(&[("/", "one")])).unwrap();
        pack.settle(None).unwrap();
        drop(pack);
        spoil(&place);
        let mut pack = place.pack("a");
        pack.take(site(&[("/", "one")])).unwrap();
        pack.settle(None).unwrap();
        assert_eq!(text(&place.site("a").unwrap(), "/"), "one");
        assert_eq!(place.names(), ["pack"]);
    }
}

#[test]
fn a_site_that_cannot_be_read_is_not_one_that_is_not_there() {
    let place = Place::new();
    place.pack("a").take(site(&[("/", "one")])).unwrap();
    let may = |path: &Utf8PathBuf, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    for path in [place.folder.clone(), place.file()] {
        may(&path, 0o000);
        let error = Published::open(&place.folder, Some(&Boot::named("a"))).unwrap_err();
        may(&path, 0o700);
        assert!(matches!(*error, Error::Read { .. }), "{path}: {error:?}");
    }
    std::fs::write(place.file(), "mine").unwrap();
    let error = Published::open(&place.folder, None).unwrap_err();
    assert!(matches!(*error, Error::Garbled { .. }), "{error:?}");
}

#[test]
fn a_list_of_more_than_its_pack_holds_is_not_believed() {
    let place = Place::new();
    place.pack("a").take(site(&[("/", "one")])).unwrap();
    let file = File::options().read(true).write(true).open(place.file()).unwrap();
    let refused = |what: &str| {
        let error = Published::open(&place.folder, Some(&Boot::named("a"))).unwrap_err();
        assert!(matches!(*error, Error::Garbled { .. }), "{what}: {error:?}");
    };
    for at in [1 << 40, u64::MAX] {
        let mut list = place.list();
        list.files.get_mut(&Route::home()).unwrap().whole.at = at;
        let mut out = Pack::end(&file).unwrap();
        let head = list.put(&mut out).unwrap();
        out.flush().unwrap();
        head.put(&file).unwrap();
        refused("a file past the end");
        for list in [Span { len: u64::MAX, ..head.list }, Span { at, ..head.list }, Span { len: 1, ..head.list }] {
            Head { list, ..head }.put(&file).unwrap();
            refused("a list past the end, or another");
        }
        Head { hash: *Hash::of(b"x").as_bytes(), ..head }.put(&file).unwrap();
        refused("a list that is not the one it says");
        list.files.get_mut(&Route::home()).unwrap().whole = Span { at: 48, len: 3 };
        let mut out = Pack::end(&file).unwrap();
        let head = list.put(&mut out).unwrap();
        out.flush().unwrap();
        head.put(&file).unwrap();
        assert!(place.site("a").is_some());
    }
}

#[test]
fn where_a_start_cannot_be_told_a_site_is_safe_before_it_is_live() {
    let place = Place::new();
    let mut pack = Pack::open(&place.folder, CHEAP, None).unwrap();
    pack.take(site(&[("/", "one")])).unwrap();
    assert!(place.list().safe && Published::open(&place.folder, None).unwrap().is_some());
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
    assert!(place.site("a").is_none() && place.site("c").is_none());
}

#[test]
fn a_list_of_more_than_its_pack_holds_is_not_built_on() {
    let place = Place::new();
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one")])).unwrap();
    pack.settle(Some(&Record::default())).unwrap();
    drop(pack);
    let mut list = place.list();
    list.record = Some(Span { at: 0, len: 1 << 60 });
    let file = File::options().read(true).write(true).open(place.file()).unwrap();
    let mut out = Pack::end(&file).unwrap();
    let head = list.put(&mut out).unwrap();
    out.flush().unwrap();
    head.put(&file).unwrap();
    let mut pack = place.pack("a");
    assert_eq!(pack.record().unwrap(), None);
    pack.take(site(&[("/", "two")])).unwrap();
    assert_eq!(text(&place.site("a").unwrap(), "/"), "two");
}

#[test]
fn what_is_no_site_is_looked_at_again_once_it_is_another() {
    let place = Place::new();
    let look = |boot: &str| Sight::of(&place.folder, Some(&Boot::named(boot))).unwrap();
    assert!(look("a").is_none());
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one")])).unwrap();
    let lost = look("b").unwrap();
    assert!(lost.current() && lost.site().unwrap().is_none());
    pack.settle(None).unwrap();
    assert!(!lost.current() && look("b").unwrap().site().unwrap().is_some());
    std::fs::write(place.file(), [1; 99]).unwrap();
    let garbled = look("a").unwrap();
    assert!(garbled.current() && garbled.site().is_err());
    drop(pack);
    place.pack("a").take(site(&[("/", "one")])).unwrap();
    assert!(!garbled.current() && look("a").unwrap().site().unwrap().is_some());
}

#[test]
fn a_pipe_in_its_place_holds_up_nobody() {
    let place = Place::new();
    std::fs::create_dir(&place.folder).unwrap();
    let made = std::process::Command::new("mkfifo").arg(place.file()).status().unwrap();
    assert!(made.success());
    let error = Published::open(&place.folder, None).unwrap_err();
    assert!(matches!(*error, Error::Garbled { .. }), "{error:?}");
}
