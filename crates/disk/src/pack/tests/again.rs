//! One build after another in the same pack.

use super::*;

#[test]
fn a_record_is_kept_with_the_site_and_outlasts_all_that_is_done_to_the_pack() {
    let place = Place::new();
    let mut pack = place.pack("a");
    assert_eq!(pack.record().unwrap(), None);
    pack.take(site(&[("/", "one")])).unwrap();
    pack.settle(Some(&Record::default())).unwrap();
    for letter in ["a", "b", "c", "d"] {
        pack.take(site(&[("/", &letter.repeat(700_000))])).unwrap();
        assert_eq!(pack.record().unwrap(), Some(Record::default()));
        pack.settle(Some(&Record::default())).unwrap();
    }
    drop(pack);
    assert_eq!(place.pack("b").record().unwrap(), Some(Record::default()));
}

#[test]
fn a_site_says_what_made_it_though_none_of_its_files_changed() {
    let place = Place::new();
    let (old, new) = (Some(Hash::of(b"old")), Some(Hash::of(b"new")));
    let mut pack = place.pack("a").by(old);
    pack.take(site(&[("/", "one")])).unwrap();
    assert_eq!(place.site("a").unwrap().by(), old);
    pack.settle(None).unwrap();
    let mut pack = pack.by(new);
    pack.take(site(&[("/", "one")])).unwrap();
    let live = place.site("b").expect("what is safe stays so when there is nothing new");
    assert_eq!(live.by(), old, "or a stop now would leave it as if all were done");
    pack.settle(None).unwrap();
    assert_eq!(place.site("b").unwrap().by(), new);
}

#[test]
fn who_opens_a_site_while_it_changes_finds_one_or_the_other() {
    let place = Place::new();
    let mut pack = place.pack("a").lasting();
    pack.take(site(&[("/", "0")])).unwrap();
    let done = std::sync::atomic::AtomicBool::new(false);
    let begin = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let reader = scope.spawn(|| {
            let mut last = 0;
            begin.wait();
            loop {
                // Asked first: what is read after the last change is that one.
                let done = done.load(std::sync::atomic::Ordering::Acquire);
                let now = text(&place.site("a").unwrap(), "/").parse().unwrap();
                assert!(last <= now, "it goes back from {last} to {now}");
                last = now;
                if done {
                    break last;
                }
            }
        });
        begin.wait();
        for n in 1..=300 {
            pack.take(site(&[("/", &n.to_string())])).unwrap();
        }
        done.store(true, std::sync::atomic::Ordering::Release);
        assert_eq!(reader.join().unwrap(), 300);
    });
}

#[test]
fn what_builds_that_stopped_halfway_left_does_not_add_up() {
    let place = Place::new();
    let page = |letter: &str| site(&[("/", &letter.repeat(700_000))]);
    let mut pack = place.pack("a");
    pack.take(page("a")).unwrap();
    pack.settle(None).unwrap();
    let (mut before, mut lighter) = (0, 0);
    for turn in 0..30 {
        // Each is live, and is never settled.
        pack.take(page(["b", "c"][turn % 2])).unwrap();
        let len = std::fs::metadata(place.file()).unwrap().len();
        assert!(len <= Pack::most(700_000) - 5 * List::MOST, "{len} bytes after {turn}");
        // Whenever the power goes there is one that is safe, though the first went with the file it was in.
        let safe = place.site("b").expect("no site outlasts a power cut");
        if len < before {
            lighter += 1;
            assert_eq!(text(&safe, "/"), ["c", "b"][turn % 2].repeat(700_000), "the one before was written anew");
        }
        before = len;
    }
    assert!(lighter > 0);
    assert_eq!(text(&place.site("a").unwrap(), "/"), "c".repeat(700_000));
}

#[test]
fn nothing_but_the_site_is_left_of_a_folder_that_is_trimmed() {
    let place = Place::new();
    Pack::trim(&place.folder).unwrap();
    let mut pack = place.pack("a");
    pack.take(site(&[("/", "one")])).unwrap();
    drop(pack);
    std::fs::write(place.folder.join("pack.next"), "").unwrap();
    std::fs::create_dir_all(place.folder.join("more/of/it")).unwrap();
    std::os::unix::fs::symlink("/etc", place.folder.join("link")).unwrap();
    // A build may shut its folders.
    std::fs::set_permissions(place.folder.join("more/of"), std::os::unix::fs::PermissionsExt::from_mode(0o000))
        .unwrap();
    Pack::trim(&place.folder).unwrap();
    assert_eq!(place.names(), ["pack"]);
    assert_eq!(text(&place.site("a").unwrap(), "/"), "one");
}
