//! What a build is kept from, as the program of the server is started.

use std::process::Command;

use model::Answer;

use crate::Place;
use crate::hand::{Hand, WORDS, filters};

/// Each page of memory that is only looked at costs the system some that the limit on it does not count, and a crash would
/// write all that was held to the disk.
#[test]
fn it_has_an_end_of_addresses_too_and_leaves_no_core() {
    let place = Place::new();
    let mut hand = Hand::new(&place, &["--confine"]);
    assert!(hand.build(false).is_some());
    let limits = std::fs::read_to_string(format!("/proc/{}/limits", hand.child.id())).unwrap();
    let of = |name: &str| {
        let line = limits.lines().find_map(|line| line.strip_prefix(name)).unwrap();
        line.split_whitespace().take(2).map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(of("Max address space"), ["64000000000"; 2]);
    assert_eq!(of("Max core file size"), ["0"; 2]);
}

#[test]
fn a_limit_the_system_does_not_take_stops_it() {
    let place = Place::new();
    let mut ink = Command::new("prlimit");
    ink.args(["--data=1073741824:1073741824", env!("CARGO_BIN_EXE_ink")]).args(WORDS);
    ink.args(["9B", "--max-memory", "2147483648B"]).current_dir(place.path());
    let (code, said) = Hand::of(ink).ended();
    assert!(code == Some(3) && said.contains("error[cli.memory]"), "{said}");
}

#[test]
fn a_confined_one_reaches_nothing_beside_its_folders() {
    let place = Place::new();
    let (cache, away) = (place.path().join("cache"), place.path().join("away"));
    std::fs::create_dir(&cache).unwrap();
    std::fs::create_dir(&away).unwrap();
    std::os::unix::fs::symlink(&away, cache.join("v1")).unwrap();
    // None is wider than the widest, so there is no JPEG, which is not held from one build to the next.
    let mut hand = Hand::new(&place, &["--confine", "--widths", "20,4096"]);
    let canal = concat!(env!("CARGO_MANIFEST_DIR"), "/../harness/fixtures/wren/pics/canal.png");
    std::fs::copy(canal, place.path().join("notes/canal.png")).unwrap();
    // Its copies have no place in the cache, so the first build makes them, and the next still holds them.
    for (text, odd) in [("One.", true), ("Two.", false)] {
        place.write("gears.md", &format!("{text} ![A canal](canal.png)\n"));
        let [live, settled] = hand.build(false).unwrap();
        assert!(matches!(live, Answer::Live { .. }), "{live:?}");
        let Answer::Settled { safe: true, trouble, .. } = settled else { panic!("{settled:?}") };
        assert_eq!(trouble.is_some_and(|trouble| trouble.contains("could not use the cache")), odd);
        assert!(place.page("/gears/").unwrap().contains(text));
    }
    assert_eq!(std::fs::read_dir(&away).unwrap().count(), 0);
    // Else each build would wait for the disk before its site is live.
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap();
    let pack = std::fs::read(place.path().join("site/pack")).unwrap();
    let knows = pack.windows(boot.trim_end().len()).any(|part| part == boot.trim_end().as_bytes());
    assert!(knows, "it knows when this system was started");
    let mut free = Hand::new(&place, &[]);
    drop(hand);
    free.live(false);
}

/// The last one is up once all threads are there, and no build is without it.
#[test]
fn every_thread_that_reads_what_a_stranger_sent_has_the_last_filter() {
    // Those that come first, one more where a processor has two numbers for a call, and the last.
    const EACH: u32 = if cfg!(target_arch = "x86_64") { 4 } else { 3 };
    // More than there are processors, so that some still start when the first is at work.
    const CREW: usize = 200;
    let place = Place::new();
    for folder in ["objects", "incoming"] {
        std::fs::create_dir(place.path().join(folder)).unwrap();
    }
    let press = [&WORDS[..], &["9B", "--max-memory", "100000000000B"]].concat();
    let shrink = ["shrink", "notes", "--cache", "cache", "--together", "100000000B", "--max-memory", "100000000000B"];
    let unpack =
        ["unpack", "objects", "incoming", "--tip", &"1".repeat(40), "--max-files", "9", "--max-file-bytes", "9B"];
    let unpack = [&unpack[..], &["--max-memory", "1000000000B"]].concat();
    // And its own, and the one that ends it with whoever started it.
    for (words, threads) in [(&press[..], CREW + 2), (&shrink, CREW + 2), (&unpack, 1)] {
        let mut ink = place.ink(words);
        ink.arg("--confine").env("RAYON_NUM_THREADS", CREW.to_string());
        let hand = Hand::of(ink);
        let wanted = filters("/proc/self".as_ref()).unwrap() + EACH;
        assert_eq!(hand.filtered(wanted), threads, "{words:?}");
    }
}

#[test]
fn how_much_must_be_held_is_said_by_whoever_starts_it() {
    let filters = |process: &str| filters(&std::path::Path::new("/proc").join(process)).unwrap();
    // A container has one for all that runs in it.
    let here = filters("self");
    for (how, held) in [("--confine=full", true), ("--confine=most", true), ("--confine=none", false)] {
        let place = Place::new();
        place.write("hi.md", "Hi.\n");
        let mut hand = Hand::new(&place, &[how]);
        assert!(
            matches!(hand.build(false).unwrap(), [Answer::Live { .. }, Answer::Settled { safe: true, .. }]),
            "{how}"
        );
        assert_eq!(filters(&hand.child.id().to_string()) > here, held, "{how}");
    }
    let (code, said) = Hand::new(&Place::new(), &["--confine=some"]).ended();
    assert!(code == Some(2) && said.contains("full, most, none"), "{said}");
}
