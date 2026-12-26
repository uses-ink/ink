//! Uploads with the rsync of this machine, as it is and as its older versions speak.

use crate::town::{Done, Town};

pub fn blog(town: &Town) {
    town.write("blog/hi.md", "Hi.\n");
    town.write("blog/notes/a.md", "One.\n");
    town.write("blog/notes/b.md", "Two.\n");
    town.write("blog/notes-old/c.md", "Three.\n");
}

pub fn fine(done: &Done) {
    assert_eq!(done.code, 0, "{} {}", done.out, done.err);
}

#[test]
fn a_folder_is_sent_and_only_what_changed_after_that() {
    let town = Town::new();
    blog(&town);
    let sent = town.rsync("wren", &["-r", "blog/"], "/");
    fine(&sent);
    assert!(sent.err.contains("http://wren.localhost"), "{}", sent.err);
    assert_eq!(town.folder("wren"), town.local("blog"));
    assert!(town.page("wren", "/notes/a/").contains("One."));
    let again = town.rsync("wren", &["-r", "-i", "blog/"], "/");
    fine(&again);
    let same = "nothing is new, so http://wren.localhost/ is as it was\nssh localhost  how it stands\n";
    assert_eq!((again.out.as_str(), again.err.as_str()), ("", same));
    let dry = town.rsync("wren", &["-r", "-n", "blog/"], "/");
    assert_eq!(dry.err, "", "one that only asks hears nothing of a site");
    town.write("blog/hi.md", "Hello.\n");
    let one = town.rsync("wren", &["-r", "--out-format=%n", "blog/"], "/");
    assert_eq!(one.out, "hi.md\n");
    assert_eq!(town.folder("wren"), town.local("blog"));
}

/// Every way the two sides have to sum up blocks and compress what is between them, each with blocks ink must find.
#[test]
fn a_change_in_a_long_file_sends_little() {
    let town = Town::new();
    let ways: [&[&str]; 7] = [
        &[],
        &["--protocol=30"],
        &["--protocol=29"],
        &["--protocol=29", "-z"],
        &["--protocol=27", "-z"],
        &["-z"],
        &["-z", "--protocol=30"],
    ];
    std::thread::scope(|scope| {
        for (at, way) in ways.into_iter().enumerate() {
            let town = &town;
            scope.spawn(move || {
                let (who, name) = (format!("wren{at}"), format!("_{at}.txt"));
                town.admit(&who, &who);
                let long = crate::version::post(3000);
                town.write(&name, &long);
                fine(&town.rsync(&who, &[&name], "/"));
                town.write(&name, &long.replacen("line 1500 ", "a new line ", 1));
                let sent = town.rsync(&who, &[way, &["--stats", &name]].concat(), "/");
                fine(&sent);
                let stat = |line: &str| line.strip_prefix("Literal data: ")?.strip_suffix(" bytes").map(str::to_owned);
                let literal = sent.out.lines().find_map(stat).unwrap().replace(',', "");
                let literal: usize = literal.parse().unwrap();
                assert!((1..2000).contains(&literal), "{way:?}: {literal} bytes were sent of {}", long.len());
                assert_eq!(town.folder(&who).get(&name).cloned().flatten(), Some(town.read(&name).into_bytes()));
            });
        }
    });
}

#[test]
fn an_empty_folder_makes_way_for_a_file_and_no_other_does() {
    let town = Town::new();
    town.write("new/a.md", "One.\n");
    town.write("new/b.md", "Two.\n");
    town.write("old/b.md/mine.md", "Mine.\n");
    std::fs::create_dir_all(town.temp.path().join("old/a.md")).unwrap();
    fine(&town.rsync("wren", &["-r", "old/"], "/"));
    let sent = town.rsync("wren", &["-r", "new/"], "/");
    assert_eq!(sent.code, 23, "{} {}", sent.out, sent.err);
    let folder = town.folder("wren");
    assert_eq!(folder.get("a.md").cloned().flatten(), Some(b"One.\n".to_vec()));
    assert!(folder.contains_key("b.md/mine.md"), "{folder:?}");
}

#[test]
fn a_dry_run_says_what_it_would_do_and_does_nothing() {
    let town = Town::new();
    town.write("old/a.md", "One.\n");
    fine(&town.rsync("wren", &["-r", "old/"], "/"));
    blog(&town);
    let dry = town.rsync("wren", &["-rni", "--delete", "blog/"], "/");
    fine(&dry);
    assert!(dry.out.contains("hi.md") && dry.out.contains("deleting") && dry.out.contains("a.md"), "{}", dry.out);
    assert_eq!(dry.err, "");
    // What the docs tell one to type: `-n` alone lists nothing at all.
    let listed = town.rsync("wren", &["-rnv", "--delete", "blog/"], "/");
    assert!(listed.out.contains("deleting a.md"), "{}", listed.out);
    assert_eq!(town.folder("wren"), town.local("old"));
}

#[test]
fn one_file_takes_the_name_it_is_given() {
    let town = Town::new();
    town.write("a.md", "One.\n");
    for to in ["b.md", "notes/", "~/deep/er/", "'with space.md'"] {
        fine(&town.rsync("wren", &["--old-args", "a.md"], to));
    }
    fine(&town.rsync("wren", &["-s", "a.md"], "kept from the shell.md"));
    let names: Vec<_> = town.folder("wren").into_keys().collect();
    let wanted =
        ["b.md", "deep", "deep/er", "deep/er/a.md", "kept from the shell.md", "notes", "notes/a.md", "with space.md"];
    assert_eq!(names, wanted);
}

#[test]
fn a_file_that_is_left_off_the_site_is_not_said_to_have_gone_well() {
    let town = Town::new();
    town.write("bad.md", "---\ntitle: x\nHi.\n");
    let done = town.rsync("wren", &["bad.md"], "/");
    assert!(!done.ok() && done.err.contains("bad.md is not on your site"), "{}", done.err);
}

#[test]
fn a_file_and_a_folder_take_each_others_place() {
    let town = Town::new();
    town.write("one/a", "a file\n");
    town.write("one/b/c.md", "in a folder\n");
    town.write("two/a/c.md", "in a folder\n");
    town.write("two/b", "a file\n");
    for from in ["one/", "two/", "one/"] {
        fine(&town.rsync("wren", &["-r", "--delete", from], "/"));
        assert_eq!(town.folder("wren"), town.local(from));
    }
    let kept = town.rsync("wren", &["-r", "two/"], "/");
    assert_eq!(kept.code, 23);
    assert!(kept.err.contains("b is a folder"), "{}", kept.err);
}

/// Old Macs ended lines in a carriage return alone, and Notepad begins each file with a byte order mark. Letters of three
/// bytes stand where one who counts lines or bytes in another way would point.
#[test]
fn a_folder_from_an_old_editor_is_published_and_its_notes_stand_on_their_lines() {
    let town = Town::new();
    town.write("blog/mac.md", "one\rsee [a](nope.md)\n三三三三三三三三三三\n");
    town.write("blog/notepad.md", "\u{feff}---\r\ntitle: 三三\r\ntitel: 三三三\r\n---\r\nHi.\r\n");
    town.write("blog/trips/_ink.toml", "\u{feff}\"三三三三\" = 1\r\n");
    town.write("blog/trips/a.md", "\u{feff}# 三三\r\n\r\nHi.\r\n");
    let sent = town.rsync("wren", &["-r", "blog/"], "/");
    fine(&sent);
    for place in ["mac.md:2:5", "notepad.md:3:1", "trips/_ink.toml:1:1"] {
        assert!(sent.err.contains(place), "{place}: {}", sent.err);
    }
    assert!(town.has("wren", "/mac/") && town.page("wren", "/notepad/").contains("<title>三三"));
    assert!(town.page("wren", "/trips/a/").contains("<title>三三"));
}
