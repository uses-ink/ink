//! A folder of pages that its name keeps off the site is told of when it comes.

use crate::rsync::fine;
use crate::town::{Done, Town};

fn sent(town: &Town, files: &[&str]) -> Done {
    for name in files {
        town.write(&format!("blog/{name}"), "One.\n");
    }
    let done = town.rsync("wren", &["-r", "blog/"], "/");
    fine(&done);
    done
}

#[test]
fn a_folder_of_pages_that_is_kept_private_is_named_with_how_many_and_why() {
    let town = Town::new();
    let done = sent(&town, &["_posts/2026-01-01-a.md", "_posts/old/b.md", "blog/_notes/c.md", "about.md"]);
    for says in [
        "3 pages are not on your site, for the _ in the names of their folders: _posts/ and blog/_notes/.\n",
        "\nto publish them, give each a name without it\n",
    ] {
        assert!(done.err.contains(says), "{says}: {}", done.err);
    }
    assert!(!done.err.contains("ink import"), "{}", done.err);
    let again = sent(&town, &["about-2.md"]);
    assert!(!again.err.contains("is not on your site"), "{}", again.err);
}

#[test]
fn a_private_folder_without_pages_and_a_private_file_are_not_told_of() {
    let done = sent(&Town::new(), &["_data/list.csv", "_later.md", "a.md"]);
    assert!(!done.err.contains("is not on your site"), "{}", done.err);
}

#[test]
fn one_private_folder_is_named_by_itself() {
    let done = sent(&Town::new(), &["_posts/a.md", "_posts/old/b.md", "about.md"]);
    let says = "_posts/ holds 2 pages and is not on your site, for the _ in its name.\nto publish them,";
    assert!(done.err.contains(says), "{}", done.err);
}

#[test]
fn every_part_with_the_mark_is_named_and_only_what_a_new_name_would_publish_is_counted() {
    let done = sent(&Town::new(), &["_a/_b/x.md", "_c/_later.md", "a.md"]);
    let says = "1 page is not on your site, for the _ in the names of its folders: _a/ and _a/_b/.";
    assert!(done.err.contains(says) && !done.err.contains("_c/ "), "{}", done.err);
}

#[test]
fn many_private_folders_are_one_short_block() {
    let files = ["a", "b", "c", "d", "e", "f", "g", "h"].map(|name| format!("_{name}/x.md"));
    let files: Vec<&str> = files.iter().map(String::as_str).chain(["about.md"]).collect();
    let done = sent(&Town::new(), &files);
    let says = "8 pages are not on your site, for the _ in the names of their folders: _a/, _b/, _c/ and 5 more.";
    assert!(done.err.contains(says), "{}", done.err);
    assert_eq!(done.err.matches("to publish").count(), 1, "{}", done.err);
}
