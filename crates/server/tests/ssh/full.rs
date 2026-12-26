//! A disk with no room left, and a folder past its own.

use crate::town::Town;

/// One whose disk keeps all it has free.
fn full() -> Town {
    Town::with(|host| host.room.spare = u64::MAX)
}

#[test]
fn an_upload_is_told_once_that_the_disk_is_full() {
    let town = full();
    for at in 0..5 {
        town.write(&format!("blog/{at}.md"), "Hi.\n");
    }
    let sent = town.rsync("wren", &["-r", "blog/"], "/");
    assert_eq!(sent.code, 23, "{}", sent.err);
    assert_eq!(sent.err.matches("out of disk space").count(), 1, "{}", sent.err);
    assert!(sent.err.contains("and 4 more like that"), "{}", sent.err);
}

#[test]
fn what_is_deleted_on_a_full_disk_is_said_to_be_kept() {
    let town = Town::with(|host| {
        host.room.spare = u64::MAX;
        host.worker.program = "/nowhere/ink".into();
    });
    town.put("wren", "hi.md", "Hi.\n");
    let gone = town.ssh("wren", &["rm", "hi.md"], b"");
    assert!(gone.err.contains("out of disk space; what you changed is kept"), "{}", gone.err);
    assert!(!town.holds("wren", "hi.md"));
}

#[test]
fn a_folder_past_a_limit_made_smaller_is_built_as_it_is_and_only_growth_is_refused() {
    let town = Town::with(|host| (host.room.total_bytes, host.room.files) = (20, 2));
    for name in ["a.md", "b.md", "c.md"] {
        town.put("wren", name, "A post as before.\n");
    }
    let edit = town.ssh("wren", &["a.md"], b"A post as after!\n");
    assert_eq!(edit.code, 0, "{}", edit.err);
    assert!(edit.err.contains("and may hold 20 B in 2"), "{}", edit.err);
    assert!(town.has("wren", "/a/") && town.has("wren", "/b/") && town.has("wren", "/c/"));
    for name in ["a.md", "d.md"] {
        let more = town.ssh("wren", &[name], b"A post that is longer than it was.\n");
        assert!(more.code != 0, "{name}: {}", more.err);
    }
    assert_eq!(town.folder("wren").len(), 3);
}

#[test]
fn the_host_gives_one_writer_more_room() {
    let town = Town::with(|host| host.room.total_bytes = 10);
    let post = b"A post longer than ten bytes.\n";
    town.put("wren", "a.md", "");
    assert!(town.ssh("wren", &["a.md"], post).code != 0);
    town.writers.allow(&"wren".parse().unwrap(), Some(model::Size(1000))).unwrap();
    let sent = town.ssh("wren", &["a.md"], post);
    assert_eq!(sent.code, 0, "{}", sent.err);
}

/// The old way of compressing looks back into what was not sent, so a refused file is still read in step.
#[test]
fn a_refused_file_in_a_compressed_upload_is_read_to_its_end() {
    let town = full();
    let long = crate::version::post(600);
    town.put("wren", "a.txt", &long);
    // What is there, which is not sent, then words that look back into it, and then another file.
    let tail: String = long.lines().skip(595).map(|line| line.replace("post", "note") + "\n").collect();
    town.write("blog/a.txt", &format!("{long}{tail}"));
    town.write("blog/b.txt", "Next.\n");
    let sent = town.rsync("wren", &["-rz", "--protocol=29", "blog/"], "/");
    assert_eq!(sent.code, 23, "{}", sent.err);
    assert!(sent.err.contains("and 1 more like that"), "{}", sent.err);
}
