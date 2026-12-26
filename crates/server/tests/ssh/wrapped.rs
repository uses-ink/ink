//! A folder sent by its name onto a site that held nothing, where what is in it was meant, is told of.

use crate::town::{Done, Town};

/// A town with a folder `My Blog` at home, and one of drafts.
fn town() -> Town {
    let town = Town::new();
    for name in ["My Blog/a.md", "My Blog/old/b.md", "_drafts/c.md", "about.md", "two/d.md"] {
        town.write(name, "One.\n");
    }
    town
}

fn told(done: &Done) -> bool {
    assert!(done.ok(), "{}", done.err);
    done.err.contains("everything is in")
}

#[test]
fn it_is_told_where_it_went_and_how_to_have_it_at_the_top() {
    type Way = fn(&Town) -> Done;
    let ways: [Way; 4] = [
        |town| town.scp("wren", &["-r", "My Blog"], "/"),
        |town| town.scp("wren", &["-O", "-r", "My Blog"], "/"),
        |town| town.rsync("wren", &["-r", "My Blog"], "/"),
        |town| town.sftp("wren", "-mkdir \"/My Blog\"\nput \"My Blog/a.md\" \"/My Blog/a.md\"\n"),
    ];
    for way in ways {
        let town = town();
        let done = way(&town);
        assert!(told(&done), "{}", done.err);
        for says in [
            "everything is in My Blog/, so it is public under /my-blog/.",
            "to take it back: ssh localhost undo",
            "to have it at the top instead, send it then with /. after the folder's name",
        ] {
            assert!(done.err.contains(says), "{says}: {}", done.err);
        }
        assert!(!done.err.contains("./"), "no path ink cannot know: {}", done.err);
        assert!(!told(&way(&town)), "once");
    }
}

#[test]
fn the_two_steps_it_tells_bring_the_pages_to_the_top() {
    let town = town();
    assert!(told(&town.scp("wren", &["-r", "My Blog"], "/")));
    assert!(town.ssh("wren", &["undo"], b"").ok());
    assert!(town.folder("wren").is_empty(), "{:?}", town.folder("wren").keys());
    assert!(!told(&town.scp("wren", &["-r", "My Blog/."], "/")));
    assert_eq!(town.folder("wren").keys().collect::<Vec<_>>(), ["a.md", "old", "old/b.md"]);
    assert!(town.has("wren", "/a/") && !town.has("wren", "/my-blog/a/"));
}

#[test]
fn a_folder_beside_others_or_sent_as_meant_is_not_told_of() {
    for words in
        [&["-r", "My Blog/."][..], &["-r", "My Blog", "about.md"], &["-r", "My Blog", "two"], &["-r", "_drafts"]]
    {
        for old in [&[][..], &["-O"]] {
            let words: Vec<&str> = old.iter().chain(words).copied().collect();
            assert!(!told(&town().scp("wren", &words, "/")), "{words:?}");
        }
    }
    let town = town();
    assert!(!told(&town.rsync("wren", &["-r", "My Blog/"], "/notes/")), "a folder that was named");
    let town = self::town();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    assert!(!told(&town.scp("wren", &["-r", "My Blog"], "/")), "the site held a page already");
}
