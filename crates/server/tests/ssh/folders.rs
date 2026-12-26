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
        "_posts/ holds 2 pages and is not on your site, for the _ in its name.\n",
        "\nto publish them, give the folder a name without it\n",
        "blog/_notes/ holds 1 page and is not on your site, for the _ in its name.\nto publish it,",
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
