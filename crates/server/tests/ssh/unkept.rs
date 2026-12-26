//! What rsync is told that ink will not take.

use crate::rsync::blog;
use crate::town::Town;

#[test]
fn what_is_not_kept_is_said_and_the_rest_is() {
    let town = Town::new();
    town.write("blog/big.md", &"x".repeat(100_001));
    town.write("blog/back\\slash.md", "x");
    town.write("blog/hi.md", "Hi.\n");
    std::os::unix::fs::symlink("hi.md", std::path::Path::new(town.root()).join("blog/link.md")).unwrap();
    let sent = town.rsync("wren", &["-a", "blog/"], "/");
    assert_eq!(sent.code, 23, "{}", sent.err);
    for said in ["big.md", "backslash", "link.md is a link", "http://wren.localhost"] {
        assert!(sent.err.contains(said), "{said}: {}", sent.err);
    }
    assert_eq!(town.sent("wren"), ["hi.md"]);
}

#[test]
fn what_ink_does_not_do_is_said_by_name() {
    let town = Town::new();
    blog(&town);
    for (words, said) in [
        (&["-r", "--link-dest=../x", "blog/"][..], "--link-dest"),
        (&["-rH", "blog/"], "-H"),
        (&["-r", "--append", "blog/"], "--append"),
        (&["-r", "--delete", "-F", "blog/"], "rsync-filter"),
        (&["-r", "--protocol=26", "blog/"], "speaks protocol 26, and ink needs 27 or later"),
    ] {
        let refused = town.rsync("wren", words, "/");
        assert_ne!(refused.code, 0);
        assert!(refused.err.contains(said), "{words:?}: {}", refused.err);
    }
    let fetched = town.fetch("wren", "/");
    assert!(fetched.err.contains("sends none"), "{}", fetched.err);
    assert_eq!(town.sent("wren"), [""; 0]);
}

#[test]
fn more_files_than_there_is_room_for_are_refused_before_any_is_sent() {
    let town = Town::new();
    for at in 0..60 {
        town.write(&format!("many/{at}.md"), "x");
    }
    let sent = town.rsync("wren", &["-r", "many/"], "/");
    // Once the two have come to terms, rsync ends with the code ink gives it: 4 is what it cannot do.
    assert_eq!(sent.code, 4, "{}", sent.err);
    assert!(sent.err.contains("more than the 50 files"), "{}", sent.err);
    assert_eq!(town.sent("wren"), [""; 0]);
}
