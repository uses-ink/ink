//! What a writer takes back, moves and looks at again.

use crate::rsync::fine;
use crate::town::Town;

#[test]
fn a_folder_deleted_by_mistake_comes_back() {
    let town = Town::new();
    town.write("blog/hi.md", "Hi.\n");
    town.write("blog/notes/a.md", "One.\n");
    fine(&town.rsync("wren", &["-r", "--delete", "blog/"], "/"));
    std::fs::create_dir(town.temp.path().join("empty")).unwrap();
    let emptied = town.rsync("wren", &["-r", "--delete", "empty/"], "/");
    fine(&emptied);
    assert!(emptied.err.ends_with("ssh localhost undo  brings back what is gone\n"), "{}", emptied.err);
    assert!(town.folder("wren").is_empty() && !town.has("wren", "/hi/"));
    let back = town.ssh("wren", &["undo"], b"");
    assert!(back.ok() && back.err.contains("/notes/a/"), "{}", back.err);
    assert_eq!(town.folder("wren"), town.local("blog"));
    assert!(town.has("wren", "/notes/a/"));
    assert!(town.ssh("wren", &["undo"], b"").ok());
    assert!(town.folder("wren").is_empty(), "a second one takes the first back");
}

#[test]
fn there_is_nothing_to_undo_before_the_first_file() {
    let done = Town::new().ssh("wren", &["undo"], b"");
    assert!(!done.ok() && done.err.contains("nothing to undo"), "{}", done.err);
}

#[test]
fn a_folder_goes_in_one_go_and_a_file_gets_another_name() {
    let town = Town::new();
    for name in ["hi.md", "/notes/a.md", "/notes/b.md"] {
        assert!(town.ssh("wren", &[name], b"Hi.\n").ok());
    }
    let moved = town.ssh("wren", &["mv", "hi.md", "notes"], b"");
    assert!(moved.ok() && town.has("wren", "/notes/hi/"), "{}", moved.err);
    assert!(moved.err.contains("`aliases` at the top of notes/hi.md"), "{}", moved.err);
    assert!(moved.err.contains("localhost/notes/hi/ in"), "{}", moved.err);
    assert!(town.ssh("wren", &["mv", "notes/hi.md", "essays/hello.md"], b"").ok(), "a new folder is made");
    assert!(town.has("wren", "/essays/hello/") && !town.has("wren", "/notes/hi/"));
    let taken = town.ssh("wren", &["mv", "essays/hello.md", "notes/a.md"], b"");
    assert!(!taken.ok() && taken.err.contains("notes/a.md is already there"), "{}", taken.err);
    let lost = town.ssh("wren", &["cat", "esays/hello.md"], b"");
    assert!(!lost.ok() && lost.err.contains("did you mean essays/hello.md?"), "{}", lost.err);
    let gone = town.ssh("wren", &["rm", "-rf", "notes"], b"");
    assert!(gone.ok() && gone.err.contains("ssh localhost undo"), "{}", gone.err);
    assert_eq!(town.ssh("wren", &["ls", "-l", "essays"], b"").out, "hello.md  4 B\n");
    assert_eq!(town.sent("wren"), ["essays"]);
    assert!(town.ssh("wren", &["undo"], b"").ok());
    assert!(town.has("wren", "/notes/a/"));
}

#[test]
fn what_ink_said_is_said_again_when_asked() {
    let town = Town::new();
    let sent = town.ssh("wren", &["hi.md"], b"See [it](gone.md).\n");
    assert!(sent.err.contains("ink.link.missing"), "{}", sent.err);
    let other = town.ssh("wren", &["b.md"], b"Fine.\n");
    assert!(!other.err.contains("ink.link.missing"), "{}", other.err);
    let check = town.ssh("wren", &[], b"");
    assert!(check.ok() && check.out.contains("ink.link.missing") && check.out.contains("2 pages"), "{}", check.out);
    let after = town.ssh("wren", &["c.md"], b"Fine.\n");
    assert!(after.err.contains("1 new, 2 as before"), "asking changes nothing: {}", after.err);
}

#[test]
fn a_site_that_is_older_than_its_folder_says_so_until_it_is_not() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"One.\n").ok());
    let old = |town: &Town| town.ssh("wren", &[], b"").out.contains("your site stays as it was until it is right");
    assert!(!old(&town));
    assert!(!town.ssh("wren", &["_ink.toml"], b"title = \n").ok());
    assert!(old(&town));
    let check = town.ssh("wren", &[], b"");
    assert!(!check.ok() && check.out.contains("_ink.toml:1:"), "{}", check.out);
    assert!(town.ssh("wren", &["undo"], b"").ok());
    assert!(!old(&town));
}

#[test]
fn a_slash_that_was_forgotten_is_told_once() {
    let town = Town::new();
    town.write("blog/hi.md", "Hi.\n");
    let said = "./blog/ with a slash after it";
    let first = town.rsync("wren", &["-r", "blog"], "/");
    assert!(first.ok() && first.err.contains(said), "{}", first.err);
    town.write("blog/b.md", "B.\n");
    let again = town.rsync("wren", &["-r", "blog"], "/");
    assert!(again.ok() && !again.err.contains(said), "it may be meant: {}", again.err);
    let whole = town.rsync("wren", &["-r", "blog/"], "/");
    assert!(whole.ok() && !whole.err.contains(said), "{}", whole.err);
    town.write("one/c.md", "C.\n");
    town.write("two/d.md", "D.\n");
    // Someone who has not been told of a slash yet.
    town.admit("rook", "rook");
    let both = town.rsync("rook", &["-r", "one", "two"], "/");
    assert!(both.ok() && !both.err.contains("with a slash after it"), "two folders are meant: {}", both.err);
}

#[test]
fn invites_are_listed_with_what_a_friend_types() {
    let town = Town::new();
    let none = town.ssh("wren", &["invites"], b"");
    assert!(none.ok() && none.out.contains("given all"), "{}", none.err);
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    assert!(town.typed("robin", &format!("robin\r{invite}\r")).ok());
    let gifts = town.writers.unused(&"robin".parse().unwrap()).unwrap();
    let listed = town.ssh("robin", &["invites"], b"").out;
    assert!(gifts.len() == 2 && gifts.iter().all(|gift| listed.contains(&gift.to_string())), "{listed}");
}

#[test]
fn a_folder_that_was_emptied_says_how_to_get_it_back() {
    let town = Town::new();
    assert!(!town.ssh("wren", &[], b"").out.contains("history"), "nothing came yet");
    assert!(town.ssh("wren", &["hi.md"], b"One.\n").ok());
    assert!(town.ssh("wren", &["rm", "hi.md"], b"").ok());
    let status = town.ssh("wren", &[], b"").out;
    assert!(status.contains("nothing is in it") && status.contains("history"), "{status}");
}

#[test]
fn history_shows_what_can_be_undone_and_undo_takes_a_number_of_it() {
    let town = Town::with(|host| host.worker.clock = || jiff::Timestamp::UNIX_EPOCH);
    let none = town.ssh("wren", &["history"], b"");
    assert!(none.ok() && none.out.contains("nothing has changed yet"), "{}", none.err);
    for (name, text) in [("a.md", "One.\n"), ("b.md", "Two.\n"), ("a.md", "Three.\n")] {
        assert!(town.ssh("wren", &[name], text.as_bytes()).ok());
    }
    assert!(town.ssh("wren", &["rm", "b.md"], b"").ok());
    insta::assert_snapshot!(town.ssh("wren", &["history"], b"").out);
    let far = town.ssh("wren", &["undo", "9"], b"");
    assert!(!far.ok() && far.err.contains("only 4") && far.err.contains("history"), "{}", far.err);
    assert!(town.ssh("wren", &["undo", "3"], b"").ok());
    assert!(town.has("wren", "/a/") && !town.has("wren", "/b/"));
    assert!(town.page("wren", "/a/").contains("One."));
    assert!(town.ssh("wren", &["undo"], b"").ok());
    assert!(town.page("wren", "/a/").contains("Three."), "that was one change too");
}
