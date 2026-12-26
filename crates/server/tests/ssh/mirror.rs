//! Folders that rsync makes alike, here and there.

use crate::rsync::fine;
use crate::town::Town;

/// The same upload into a folder of this machine and into ink leaves the same behind.
#[test]
fn what_is_deleted_is_what_rsync_deletes() {
    let cases: [&[&str]; 13] = [
        &["-r", "--ignore-existing", "new/"],
        &["-r", "--existing", "new/"],
        &["-rz", "--compress-level=0", "--modify-window=2", "--delay-updates", "new/"],
        &["-r", "--delete", "new/"],
        &["-r", "--delete", "--exclude=*.tmp", "new/"],
        &["-r", "--delete", "--exclude=/keep/", "--include=notes/***", "--exclude=old", "new/"],
        &["-r", "--delete-excluded", "--exclude=*.tmp", "new/"],
        &["-r", "--delete-before", "--filter=protect notes/x.md", "new/"],
        &["-r", "--delete", "--filter=-p *.tmp", "new/"],
        &["-r", "--delete", "new/notes"],
        &["-rR", "--delete", "new/./notes/"],
        // Folders that are only on the way to what is sent lose nothing.
        &["-rR", "--protocol=29", "--delete", "new/./notes/", "new/./swap/a.md"],
        &["-rR", "--protocol=31", "--delete", "new/./notes/", "new/./swap/a.md"],
    ];
    std::thread::scope(|scope| {
        for (at, words) in cases.into_iter().enumerate() {
            scope.spawn(move || {
                let town = Town::new();
                for name in [
                    "a.md",
                    "a.tmp",
                    "keep/a.md",
                    "keep/b.tmp",
                    "notes/a.md",
                    "notes/x.md",
                    "old/deep/a.md",
                    "old/deep/b.tmp",
                    "swap/a.md",
                    "swap/b.md",
                ] {
                    town.write(&format!("here/{name}"), "old\n");
                }
                for name in ["a.md", "notes/a.md", "new.md", "new.tmp", "swap/a.md"] {
                    town.write(&format!("new/{name}"), "the new one\n");
                }
                // Each a file on one side and a folder on the other, which only those that skip meet.
                if matches!(words[1], "--ignore-existing" | "--existing") {
                    town.write("here/turned", "old\n");
                    town.write("new/turned/in.md", "the new one\n");
                    town.write("new/more/in.md", "the new one\n");
                }
                fine(&town.rsync("wren", &["-r", "here/"], "/"));
                // One that names its protocol keeps it: the later of the two options counts.
                let version = ["--protocol=29", "--protocol=30", "--protocol=31"][at % 3];
                let sent = town.rsync("wren", &[&[version][..], words].concat(), "/");
                let local = town.local_rsync(&[words, &["here/"]].concat());
                assert_eq!(sent.code, local.code, "{words:?}: {}{}", sent.err, local.err);
                assert_eq!(town.folder("wren"), town.local("here"), "{words:?}");
            });
        }
    });
}

#[test]
fn what_is_there_already_decides_where_a_file_lands() {
    let town = Town::new();
    town.write("blog/b.md", "What was.\n");
    town.write("blog/notes/c.md", "See.\n");
    town.write("a.md", "New.\n");
    town.write("d.md", "Dee.\n");
    fine(&town.rsync("wren", &["-r", "blog/"], "/"));
    fine(&town.rsync("wren", &["a.md"], "b.md"));
    fine(&town.rsync("wren", &["a.md"], "notes"));
    for (words, to) in [(&["a.md", "d.md"][..], "b.md"), (&["a.md"], "b.md/")] {
        let refused = town.rsync("wren", words, to);
        assert!(!refused.ok() && refused.err.contains("b.md is a file, so nothing can go in it"), "{}", refused.err);
    }
    let folder = town.folder("wren");
    assert_eq!(folder.keys().collect::<Vec<_>>(), ["b.md", "notes", "notes/a.md", "notes/c.md"]);
    assert_eq!(folder.get("b.md").cloned().flatten(), Some(b"New.\n".to_vec()));
}

#[test]
fn what_became_a_link_is_deleted_with_the_rest() {
    let town = Town::new();
    town.write("blog/a.md", "Mine.\n");
    town.write("blog/b.md", "Yours.\n");
    fine(&town.rsync("wren", &["-r", "blog/"], "/"));
    std::fs::remove_file(town.temp.path().join("blog/a.md")).unwrap();
    std::os::unix::fs::symlink("b.md", town.temp.path().join("blog/a.md")).unwrap();
    let sent = town.rsync("wren", &["-a", "--delete", "blog/"], "/");
    fine(&sent);
    assert!(sent.err.contains("a.md is a link"), "{}", sent.err);
    assert_eq!(town.sent("wren"), ["b.md"]);
}

/// A list says more or less of each file, and in another shape, by the options and the protocol of its client.
#[test]
fn every_protocol_reads_a_list_with_all_it_can_say() {
    let town = Town::new();
    for name in ["a.md", "notes/a.md", "notes/b.md", "notes-old/c.md"] {
        town.write(&format!("blog/{name}"), "Mine.\n");
    }
    let blog = std::path::Path::new(town.root()).join("blog");
    std::os::unix::fs::symlink("a.md", blog.join("link.md")).unwrap();
    let _socket = std::os::unix::net::UnixListener::bind(blog.join("notes/socket")).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(blog.join("notes/pipe")).status().unwrap().success());
    town.write("other/notes/gone.md", "Old.\n");
    let cases: [&[&str]; 3] = [&["-a"], &["-aUc", "--numeric-ids"], &["-aR"]];
    std::thread::scope(|scope| {
        for protocol in 27..=31 {
            let town = &town;
            scope.spawn(move || {
                let who = format!("wren{protocol}");
                town.admit(&who, &who);
                for (at, words) in cases.into_iter().enumerate() {
                    fine(&town.rsync(&who, &["-r", "other/"], "/"));
                    let version = format!("--protocol={protocol}");
                    let from = if at == 2 { "blog/./" } else { "blog/" };
                    // rsync itself loses its place when it sends times of reading in protocol 27.
                    let words = if at == 1 && protocol < 28 { &["-ac", "--numeric-ids"][..] } else { words };
                    let sent = town.rsync(&who, &[words, &[&version, "--delete", from]].concat(), "/");
                    assert_eq!(sent.code, 0, "{protocol} {words:?}: {}", sent.err);
                    for said in ["link.md is a link", "notes/pipe", "notes/socket"] {
                        assert!(sent.err.contains(said), "{protocol} {words:?} {said}: {}", sent.err);
                    }
                    let held: Vec<_> = town.folder(&who).into_keys().collect();
                    let names = ["a.md", "notes", "notes-old", "notes-old/c.md", "notes/a.md", "notes/b.md"];
                    assert_eq!(held, names, "{protocol} {words:?}");
                }
            });
        }
    });
}
