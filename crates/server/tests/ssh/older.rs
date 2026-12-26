//! Rsync 3.0 and 3.1, still on many machines: protocol 30 or 31, with nothing agreed on.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;

use crate::rsync::fine;
use crate::town::Town;
use crate::version::post;

#[test]
fn an_rsync_that_agrees_on_nothing_is_spoken() {
    let town = Town::new();
    let long = post(3000);
    town.write("blog/_long.txt", &long);
    town.write("blog/notes/a.md", "One.\n");
    fine(&town.older_rsync("wren", &["-a", "blog/"], "/"));
    let ways: [&[&str]; 3] = [&["-a"], &["-az"], &["-ac", "--protocol=30"]];
    for (at, way) in ways.into_iter().enumerate() {
        town.write("blog/_long.txt", &long.replacen("line 1500 ", &"new ".repeat(at + 1), 1));
        let sent = town.older_rsync("wren", &[way, &["--debug=NSTR", "--stats", "blog/"]].concat(), "/");
        fine(&sent);
        assert!(!sent.out.contains("negotiated"), "it agreed after all: {}", sent.out);
        assert_eq!(town.folder("wren"), town.local("blog"), "{way:?}");
    }
    // One that could not read all of its files says so in the list, and then nothing is deleted.
    town.write("blog/shut/b.md", "Two.\n");
    let shut = town.temp.path().join("blog/shut");
    std::fs::set_permissions(&shut, Permissions::from_mode(0o000)).unwrap();
    std::fs::remove_file(town.temp.path().join("blog/notes/a.md")).unwrap();
    let sent = town.older_rsync("wren", &["-a", "--delete", "blog/"], "/");
    std::fs::set_permissions(&shut, Permissions::from_mode(0o700)).unwrap();
    assert_eq!(sent.code, 23, "{}", sent.err);
    assert!(town.folder("wren").contains_key("notes/a.md"), "{}", sent.err);
}
