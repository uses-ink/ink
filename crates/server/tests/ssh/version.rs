//! Uploads as each version of the protocol sends them.

use crate::town::Town;

/// A post of so many lines, no two the same.
pub fn post(lines: usize) -> String {
    (0..lines).fold(String::new(), |post, line| post + "line " + &line.to_string() + " of a long post\n")
}

/// Sends a folder in every way a version can, changed a little each time. The first cannot tell when a file was last
/// read: the mark for it does not fit in what it sends.
fn speaks(version: &str, visits: &str) {
    let town = Town::new();
    let long = post(3000);
    // Each switch is another length, for a change that leaves the size and the second alone is not seen.
    for words in [&["-r"][..], &["-rz"], &["-avz", "--delete"], &["-rc"], &["-rWI"], &[visits]] {
        let mark = words.join("");
        // Private, so that no build has them to render.
        town.write("blog/_long.txt", &long.replacen("line 1500 ", &mark, 1));
        town.write(&format!("blog/_in/{mark}.txt"), &mark);
        let sent = town.rsync("wren", &[&[version][..], words, &["blog/"]].concat(), "/");
        assert_eq!(sent.code, 0, "{mark}: {} {}", sent.out, sent.err);
        assert!(town.folder("wren") == town.local("blog"), "{mark} left something else");
    }
}

/// The version of rsync 2.6.0, and of the openrsync that comes with macOS.
#[test]
fn protocol_27_is_spoken() {
    speaks("--protocol=27", "-avzi");
}

#[test]
fn protocol_28_is_spoken() {
    speaks("--protocol=28", "-avUz");
}

/// The version of the rsync that came with macOS for long, 2.6.9.
#[test]
fn protocol_29_is_spoken() {
    speaks("--protocol=29", "-avUz");
}

#[test]
fn protocol_30_is_spoken() {
    speaks("--protocol=30", "-avUz");
}

#[test]
fn protocol_31_is_spoken() {
    speaks("--protocol=31", "-avUz");
}
