//! No more room where builds write: one of them may have been taken over, and filled it.

use std::io::Write as _;

use crate::place::Place;
use crate::running::Running;

/// So much for one writer that whatever disk this runs on has less free.
const TIGHT: [&str; 2] = ["--writer.cache", "900000GiB"];

/// A server whose builds have no room for as long as the `filler` is there, of which wren sends a post.
fn sent(place: &Place, filler: &str, words: &[&str]) -> (Running, bool) {
    let ink = env!("CARGO_BIN_EXE_ink-server");
    let short = format!(
        "#!/bin/sh\n[ \"$1\" = press ] && [ -e '{filler}' ] && {{ read -r _; echo '\"full\"'; exit 3; }}\nexec '{ink}' \"$@\"\n"
    );
    std::fs::write(place.at("gated"), short).unwrap();
    let running = place.told(words);
    let mut post = place.send(&running, "hi.md");
    post.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    let done = post.wait().unwrap().success();
    (running, done)
}

fn fill(place: &Place, at: &str) {
    let path = place.at("ink").join(at);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "much").unwrap();
}

#[test]
fn a_build_that_filled_it_loses_what_it_left_and_is_done_again() {
    for filler in ["scratch/builds/wren/cache/a", "scratch/builds/wren/site/more"] {
        let place = Place::new();
        fill(&place, filler);
        fill(&place, "scratch/builds/robin/cache/a");
        let (_running, done) = sent(&place, filler, &[]);
        assert!(done && place.page().contains("Hi."), "{filler}");
        assert!(place.at("ink/scratch/builds/robin/cache/a").exists(), "{filler}: it is not robin's doing");
    }
}

#[test]
fn what_others_left_goes_when_that_is_not_enough_and_their_sites_stay() {
    for filler in ["cache/a", "site/more", "incoming/pack/a"].map(|at| format!("scratch/builds/robin/{at}")) {
        let place = Place::new();
        fill(&place, &filler);
        fill(&place, "scratch/builds/robin/site/pack");
        let (_running, done) = sent(&place, &filler, &TIGHT);
        assert!(done && place.page().contains("Hi."), "{filler}");
        assert!(place.at("ink/scratch/builds/robin/site/pack").exists(), "{filler}: that is their site");
    }
}

#[test]
fn a_build_that_says_so_while_there_is_room_costs_others_nothing() {
    let place = Place::new();
    fill(&place, "scratch/builds/robin/cache/a");
    let (mut running, done) = sent(&place, "scratch/builds/robin/cache/a", &["--build.time", "2s"]);
    assert!(!done);
    running.hear("there is no more room, and there is");
    assert!(place.at("ink/scratch/builds/robin/cache/a").exists());
}

#[test]
fn a_site_that_is_live_and_could_not_be_made_safe_is_built_again() {
    let place = Place::new();
    let ink = env!("CARGO_BIN_EXE_ink-server");
    // Says of all it did that there was no room to make it safe.
    let short = format!(
        "#!/bin/sh\n[ \"$1\" = press ] && [ -e filler ] && \\\n    exec '{ink}' \"$@\" | sed -u 's/\"safe\":true,\"short\":false/\"safe\":false,\"short\":true/'\nexec '{ink}' \"$@\"\n"
    );
    std::fs::write(place.at("gated"), short).unwrap();
    std::fs::write(place.at("ink/filler"), "").unwrap();
    fill(&place, "scratch/builds/robin/cache/a");
    let mut running = place.told(&["--build.time", "2s", TIGHT[0], TIGHT[1]]);
    let mut post = place.send(&running, "hi.md");
    post.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    assert!(post.wait().unwrap().success() && place.page().contains("Hi."));
    running.hear("all that they left beside sites is deleted");
    assert!(place.at("ink/scratch/due/wren").exists(), "a power cut would lose it");
    std::fs::remove_file(place.at("ink/filler")).unwrap();
    assert!(running.hear("built handle=").contains("live=true"));
    place.settled();
    assert!(!place.at("ink/scratch/builds/robin/cache/a").exists());
}

#[test]
fn a_post_there_was_no_room_for_is_built_once_there_is() {
    let place = Place::new();
    // Nobody's, so nobody deletes it.
    std::fs::write(place.at("ink/filler"), "").unwrap();
    let (mut running, done) = sent(&place, "filler", &["--build.time", "2s"]);
    assert!(!done && place.at("ink/writers/wren/folder/hi.md").exists());
    running.hear("there is no room for builds");
    std::fs::remove_file(place.at("ink/filler")).unwrap();
    assert!(running.hear("built handle=").contains("live=true"));
    assert!(place.page().contains("Hi."));
}
