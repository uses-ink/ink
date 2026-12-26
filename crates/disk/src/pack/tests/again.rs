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
