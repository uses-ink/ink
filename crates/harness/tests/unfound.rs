//! What a search of a site does not find, because the site does not show it to everyone, and does once it is shown.

#![cfg(test)]

use ink_harness::{Case, Outcome};
use site::Query;

/// The pages a search for this finds.
fn found(built: &Outcome, typed: &str) -> Vec<String> {
    let findable = built.built().artifacts.findable.as_ref().unwrap();
    let Ok(found) = Query::of(typed).find(findable, |_| true);
    found.hits.iter().map(|hit| hit.page.to_string()).collect()
}

/// Each of these is found on this page alone, or nowhere.
#[track_caller]
fn all(built: &Outcome, typed: &[&str], page: Option<&str>) {
    for typed in typed {
        assert_eq!(found(built, typed), page.into_iter().collect::<Vec<_>>(), "{typed}");
    }
}

#[test]
fn a_draft_is_not_found_by_its_title_name_tags_or_words() {
    let words = ["titleword", "openword", "tagword", "headword", "noteword", "nameword"];
    let text = "tags: [tagword]\n---\n# Titleword\n\nOpenword[^1].\n\n## Headword\n\n[^1]: Noteword.\n";
    let case = Case::new("search for a draft").file("a.md", "# A\n");
    let built = case.file("nameword.md", &format!("---\ndraft: true\n{text}")).build();
    all(&built, &words, None);
    let public = built.then().file("nameword.md", &format!("---\n{text}")).build();
    all(&public, &words[..5], Some("/nameword/"));
}

#[test]
fn the_draft_of_a_readme_is_not_found_on_the_home_page_or_in_a_section() {
    let case = Case::new("search for the draft of a readme")
        .file("notes/a.md", "# A\n")
        .file("_ink.toml", "title = \"wren\"\n");
    let draft = |text: &str| format!("---\ndraft: true\n---\n{text}");
    let (home, notes) = ("# Homehead\n\nHomeword.\n", "# Noteshead\n\nNotesword.\n");
    let built = case.file("_readme.md", &draft(home)).file("notes/_readme.md", &draft(notes)).build();
    all(&built, &["homehead", "homeword", "noteshead", "notesword"], None);
    all(&built, &["notes"], Some("/notes/"));
    let public = built.then().file("_readme.md", home).file("notes/_readme.md", notes).build();
    all(&public, &["homehead", "homeword"], Some("/"));
    all(&public, &["noteshead", "notesword"], Some("/notes/"));
}

#[test]
fn what_only_a_draft_shows_is_not_found_and_the_page_that_links_the_same_file_is() {
    let text = "# Plan\n\n![altword](picname.png \"captionword\")\n\n[linkword](filename.csv)\n";
    let case = Case::new("search for what a draft shows")
        .file("plan.md", &format!("---\ndraft: true\n---\n{text}"))
        .file("open.md", "# Open\n\n[tableword](both.csv)\n")
        .file("other.md", "---\ndraft: true\n---\n# Other\n\n[otherword](both.csv)\n")
        .file("filename.csv", "insideword\n")
        .file("both.csv", "bothword\n")
        .picture("picname.png", 4, 4);
    let built = case.build();
    all(&built, &["altword", "captionword", "linkword", "otherword", "plan"], None);
    all(&built, &["picname", "png", "filename", "csv", "insideword", "both", "bothword"], None);
    all(&built, &["tableword", "open"], Some("/open/"));
    let public = built.then().file("plan.md", text).build();
    all(&public, &["altword", "captionword", "linkword", "plan"], Some("/plan/"));
}

#[test]
fn a_file_no_page_links_to_is_not_found() {
    let case =
        Case::new("search for a file nobody links to").file("a.md", "# A\n").file("loosename.csv", "looseword\n");
    let case = case.file("loosetext.txt", "looseline\n").picture("loosepic.png", 4, 4);
    let built = case.build();
    all(&built, &["loosename", "looseword", "loosetext", "looseline", "loosepic", "csv", "txt", "png"], None);
    all(&built, &["a"], Some("/a/"));
}

#[test]
fn a_post_is_not_found_before_its_day() {
    let post = "---\ntags: [tagword]\n---\n# Titleword\n\nOpenword ![altword](p.png \"captionword\")\n";
    let words = ["titleword", "openword", "altword", "captionword", "tagword", "2027"];
    let case = Case::new("search for a post to come").file("a.md", "# A\n").file("2027-01-01-nameword.md", post);
    let built = case.picture("p.png", 4, 4).host(|plan| plan.set("now", "2026-12-31T12:00:00Z")).build();
    all(&built, &words, None);
    all(&built, &["nameword"], None);
    let next = built.then().host(|plan| plan.set("now", "2027-01-01T12:00:00Z")).build();
    all(&next, &words, Some("/nameword/"));
}

#[test]
fn a_page_with_old_addresses_is_found_once_and_at_its_own() {
    let text = "---\naliases: [/oldname/, /older/name.html]\n---\n# Titleword\n\nOpenword.\n";
    let case = Case::new("search for a page that moved").file("a.md", "# A\n").file("nameword.md", text);
    let built = case.file("_ink.toml", "aliases = [\"/index.xml\"]\n").file("2026-01-01-b.md", "# B\n").build();
    assert!(built.artifact("/oldname/").is_some() && built.artifact("/index.xml").is_some());
    all(&built, &["titleword", "openword"], Some("/nameword/"));
    all(&built, &["oldname", "older", "html", "index", "xml"], None);
}
