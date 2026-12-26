//! What a client is told of each file, and what it goes by when it asks.

use std::fs::File;
use std::time::{Duration, SystemTime};

use crate::rsync::fine;
use crate::town::Town;

#[test]
fn what_is_new_and_what_is_deleted_is_counted() {
    let town = Town::new();
    for name in ["a.md", "b.md", "c.md", "one/d.md", "two/e.md"] {
        town.write(&format!("old/{name}"), "Old.\n");
    }
    std::fs::create_dir_all(town.temp.path().join("old/bare")).unwrap();
    fine(&town.rsync("wren", &["-r", "old/"], "/"));
    assert!(town.folder("wren").contains_key("bare"), "an empty folder is a folder");
    town.write("new/a.md", "Newer.\n");
    town.write("new/f.md", "New.\n");
    town.write("new/more/g.md", "New.\n");
    fine(&town.rsync("wren", &["-r", "--existing", "new/"], "/"));
    assert!(!town.folder("wren").contains_key("more"), "only what is there already");
    let sent = town.rsync("wren", &["-r", "-i", "--delete", "--stats", "new/"], "/");
    fine(&sent);
    for line in ["<f+++++++++ f.md", "<f+++++++++ more/g.md", "Number of deleted files: 7 (reg: 4, dir: 3)"] {
        assert!(sent.out.lines().any(|said| said == line), "{line}: {}", sent.out);
    }
}

#[test]
fn a_time_is_kept_as_the_client_sent_it() {
    let town = Town::new();
    let then = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let hour = Duration::from_secs(3600);
    let write = |text: &str, at: SystemTime| {
        town.write("a.md", text);
        File::options().write(true).open(town.temp.path().join("a.md")).unwrap().set_modified(at).unwrap();
    };
    let held = || town.folder("wren").get("a.md").cloned().flatten().unwrap();
    for protocol in ["--protocol=29", "--protocol=31"] {
        write("First.\n", then);
        fine(&town.rsync("wren", &["-rtI", protocol, "a.md"], "/"));
        write("Older than what is there.\n", then - hour);
        fine(&town.rsync("wren", &["-rtu", protocol, "a.md"], "/"));
        assert_eq!(held(), b"First.\n", "{protocol}");
        let kept = town.layout.folder(&"wren".parse().unwrap()).join("a.md");
        assert_eq!(kept.metadata().unwrap().modified().unwrap(), then, "{protocol}");
        write("Newer.\n", then + hour);
        fine(&town.rsync("wren", &["-rtu", protocol, "a.md"], "/"));
        assert_eq!(held(), b"Newer.\n", "{protocol}");
    }
}
