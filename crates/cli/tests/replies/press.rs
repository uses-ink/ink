//! What a server and the program that builds for it say to one another.

use std::io::Write as _;
use std::process::Command;

use disk::{Boot, Pack, Published, Squeeze};
use model::Answer;

use crate::Place;
use crate::hand::{Hand, WORDS};

impl Place {
    fn page(&self, route: &str) -> Option<String> {
        let folder = camino::Utf8PathBuf::from_path_buf(self.path().join("site")).unwrap();
        let site = Published::open(&folder, Boot::now().as_ref()).unwrap()?;
        Some(String::from_utf8(site.read(&route.parse().unwrap()).unwrap()).unwrap())
    }

    pub fn write(&self, name: &str, text: &str) {
        std::fs::write(self.path().join("notes").join(name), text).unwrap();
    }
}

#[test]
fn a_build_after_another_says_what_is_new_whoever_does_it() {
    let place = Place::new();
    let mut hand = Hand::new(&place, &[]);
    assert!(hand.live(false).contains("gears.md"));
    place.write("gears.md", "Teeth, again.\n");
    std::fs::remove_file(place.path().join("notes/plan.md")).unwrap();
    let new = "~ gears.md  page     /gears/\n- plan.md   removed\n\n1 changed, 1 removed, 3 as before\n";
    assert_eq!(hand.live(false), new);
    assert!(place.page("/gears/").unwrap().contains("Teeth, again."));
    assert!(hand.live(true).contains("canal.md"), "all of it, when that is asked for");
    drop(hand);
    place.write("gears.md", "Teeth, once more.\n");
    let said = Hand::new(&place, &["--once"]).live(false);
    assert!(said.contains("~ gears.md") && said.contains("3 as before") && !said.contains("canal.md"), "{said}");
    std::fs::write(place.path().join("site/pack"), "of another ink").unwrap();
    assert!(Hand::new(&place, &["--once"]).live(false).contains("canal.md"), "all is new to it");
}

#[test]
fn what_a_first_whole_report_told_is_not_told_again() {
    let place = Place::new();
    let mut hand = Hand::new(&place, &[]);
    assert!(hand.live(true).contains("canal.md"));
    assert!(!hand.live(false).contains("canal.md"));
}

/// The whole report tells of every file as new. What was published before it is still known after it.
#[test]
fn a_whole_report_forgets_no_jpeg_that_was_published() {
    let place = Place::new();
    let canal = concat!(env!("CARGO_MANIFEST_DIR"), "/../harness/fixtures/wren/pics/canal.png");
    std::fs::copy(canal, place.path().join("notes/canal.png")).unwrap();
    place.write("2026-01-01-ride.md", "![A canal](canal.png)\n");
    let mut hand = Hand::new(&place, &["--widths", "20"]);
    hand.live(false);
    std::fs::remove_file(place.path().join("notes/2026-01-01-ride.md")).unwrap();
    hand.live(true);
    drop(hand);
    let folder = camino::Utf8PathBuf::from_path_buf(place.path().join("site")).unwrap();
    let record = Pack::open(folder, Squeeze::default(), Boot::now()).unwrap().record().unwrap().unwrap();
    assert!(record.promised(&"canal.png".parse().unwrap(), &"/canal.png-20w.jpg".parse().unwrap()));
}

#[test]
fn a_folder_that_does_not_build_leaves_the_site_and_the_next_build_be() {
    let place = Place::new();
    let mut hand = Hand::new(&place, &[]);
    hand.live(false);
    place.write("_ink.toml", "title = \n");
    let [refused, settled] = hand.build(false).unwrap();
    assert!(
        matches!(&refused, Answer::Refused { report, .. } if report.contains("line 1 of _ink.toml is wrong")),
        "{refused:?}"
    );
    assert_eq!(settled, Answer::Settled { safe: true, short: false, trouble: None });
    assert!(place.page("/gears/").unwrap().contains("Teeth."));
    place.write("_ink.toml", "title = \"wren\"\n");
    place.write("gears.md", "Cogs.\n");
    hand.live(false);
    assert!(place.page("/gears/").unwrap().contains("Cogs."));
}

#[test]
fn a_report_is_cut_where_it_was_told_to() {
    let place = Place::new();
    let mut hand = Hand::of(place.ink(&[&WORDS[..], &["9B", "--max-memory", "1000000000B"]].concat()));
    let said = hand.live(false);
    let (first, more) = said.split_once('\n').unwrap();
    assert!(first.len() <= 9 && said.ends_with("and more, too much to show\n"), "{first:?} {more:?}");
}

#[test]
fn it_ends_after_one_build_when_told_to_and_with_whoever_asked() {
    let place = Place::new();
    let mut once = Hand::new(&place, &["--once"]);
    once.live(false);
    assert_eq!(once.ended().0, Some(0));
    let mut hand = Hand::new(&place, &[]);
    hand.live(false);
    drop(hand.to.take());
    assert!(hand.ended().0.is_some());
    let mut lost = Hand::new(&place, &[]);
    writeln!(lost.to.as_mut().unwrap(), "build it").unwrap();
    let (code, said) = lost.ended();
    assert!(code == Some(3) && said.contains("error[cli.order]"), "{said}");
    // One in the middle of its work ends as well: this one waits for the folder of the site.
    let folder = std::fs::File::open(place.path().join("site")).unwrap();
    folder.lock().unwrap();
    let mut stuck = Hand::new(&place, &[]);
    drop(stuck.to.take());
    assert_eq!(stuck.ended().0, Some(3));
}

#[test]
fn a_build_past_its_memory_is_stopped() {
    let place = Place::new();
    place.write("big.md", &"word ".repeat(300_000));
    let mut hand = Hand::of(place.ink(&[&WORDS[..], &["9B", "--max-memory", "4000000B"]].concat()));
    assert_eq!(hand.build(false), None);
    assert_ne!(hand.ended().0, Some(0));
    assert_eq!(place.page("/big/"), None);
}

#[test]
fn a_site_that_has_no_place_is_named() {
    let place = Place::new();
    let mut words = WORDS;
    words[3] = "notes/gears.md/x";
    let hand = Hand::of(place.ink(&[&words[..], &["9B", "--max-memory", "1000000000B"]].concat()));
    let (code, said) = hand.ended();
    assert!(code == Some(3) && said.contains("error[cli.folder]"), "{said}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_limit_the_system_does_not_take_stops_it() {
    let place = Place::new();
    let mut ink = Command::new("prlimit");
    ink.args(["--data=1073741824:1073741824", env!("CARGO_BIN_EXE_ink")]).args(WORDS);
    ink.args(["9B", "--max-memory", "2147483648B"]).current_dir(place.path());
    let (code, said) = Hand::of(ink).ended();
    assert!(code == Some(3) && said.contains("error[cli.memory]"), "{said}");
}

#[cfg(target_os = "linux")]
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

#[cfg(target_os = "linux")]
#[test]
fn how_much_must_be_held_is_said_by_whoever_starts_it() {
    let filters = |process: &str| -> u32 {
        let status = std::fs::read_to_string(format!("/proc/{process}/status")).unwrap();
        status.lines().find_map(|line| line.strip_prefix("Seccomp_filters:")).unwrap().trim().parse().unwrap()
    };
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
