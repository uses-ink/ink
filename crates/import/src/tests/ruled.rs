use super::hidden::{ELEVENTY, HEXO, HUGO, JEKYLL, shown};
use super::{carried, left, texts};

#[test]
fn what_is_said_once_for_many_pages_holds_them_back() {
    let (page, section) = ("---\ntitle: a\n---\nHIDDEN\n", "content/posts/_index.md");
    for (program, file, says, by) in [
        (JEKYLL, "_config.yml", "exclude: [_posts/*-a.md]\n", "exclude"),
        (JEKYLL, "_config.yml", "exclude: _posts/\n", "exclude"),
        (JEKYLL, "_config.yml", "exclude: [_posts/2026]\n", "exclude"),
        (JEKYLL, "_config.yml", "exclude: [_po]\n", "exclude"),
        (JEKYLL, "_config.yml", "defaults:\n- scope: {path: _pos}\n  values: {published: false}\n", "defaults"),
        (
            JEKYLL,
            "_config.yml",
            "defaults:\n- scope: {path: '', type: posts}\n  values: {published: false}\n",
            "defaults",
        ),
        (JEKYLL, "_config.yml", "defaults:\n- scope: {path: _posts}\n  values: {password: x}\n", "defaults"),
        (HEXO, "_config.yml", "exclude: ['_posts/**']\n", "exclude"),
        (ELEVENTY, ".eleventyignore", "# not yet\n2026-*.md\n", ".eleventyignore"),
        (HUGO, section, "---\ncascade:\n  draft: true\n---\n", section),
        (HUGO, section, "---\ncascade:\n- build: {render: never}\n  _target: {path: '/posts/**'}\n---\n", section),
        (HUGO, section, "---\ndraft: true\n---\n", section),
        (HUGO, "hugo.toml", "[[cascade]]\ndraft = true\n[cascade.target]\npath = '/posts/*'\n", "cascade"),
        (HUGO, "hugo.toml", "ignoreFiles = ['-a\\.md$']\n", "ignoreFiles"),
    ] {
        assert_eq!(shown(program, &[(file, says)], page), (false, vec![by.to_owned()]), "{says}");
    }
    for (program, file, says) in [
        (JEKYLL, "_config.yml", "exclude: [posts, a.md, vendor]\n"),
        (JEKYLL, "_config.yml", "defaults:\n- scope: {path: '', type: pages}\n  values: {published: false}\n"),
        (JEKYLL, "_config.yml", "defaults:\n- scope: {path: other}\n  values: {published: false}\n"),
        (HUGO, "content/other/_index.md", "---\ncascade:\n  draft: true\n---\n"),
        (HUGO, section, "---\ncascade:\n  title: b\n---\n"),
        (HUGO, section, "---\ncascade:\n  draft: true\n  _target: {kind: section}\n---\n"),
    ] {
        assert_eq!(shown(program, &[(file, says)], page), (true, Vec::new()), "{says}");
    }
    let open = "---\ndraft: false\n---\nHIDDEN\n";
    let says = [(section, "---\ncascade:\n  draft: true\n---\n")];
    assert_eq!(shown(HUGO, &says, open), (true, Vec::new()), "a page counts before its folder");
}

/// ink shows a post from its day on.
#[test]
fn a_post_is_seen_no_earlier_than_it_was_to_be() {
    for (says, day) in [
        ("date: 2020-01-02\npublishDate: 2099-03-04", "date: 2099-03-04\n"),
        ("publishDate: 2099-03-04", "date: 2099-03-04\n"),
        ("date: 2020-01-02\npublishDate: 2019-03-04", "date: 2020-01-02\n"),
    ] {
        let (_, carried) = carried(&[(HUGO.0, ""), (HUGO.1, &format!("---\n{says}\n---\nx\n"))]);
        let made = texts(&carried)["posts/2026-01-02-a.md"].replace('"', "");
        assert!(made.contains(day), "{says} is\n{made}");
    }
}

#[test]
fn a_file_the_settings_leave_out_does_not_come_along() {
    let files = [("_config.yml", "exclude: [secret]\n"), ("secret/key.txt", "x"), ("open.txt", "x"), (JEKYLL.1, "x\n")];
    let (_, carried) = carried(&files);
    assert_eq!(left(&carried), ["secret/key.txt"]);
}
#[test]
fn a_writing_that_cannot_be_read_is_held_back_when_something_in_it_is() {
    let bad = "---\ntitle: a: b: c\n---\n";
    for text in ["<p hidden>HIDDEN</p>", "{{< mystery >}}HIDDEN{{< /mystery >}}"] {
        let (shown, by) = shown(HUGO, &[], &format!("{bad}{text}\n"));
        assert!(!shown && by.len() == 1, "{text}: {by:?}");
    }
}

#[test]
fn the_first_name_for_a_day_is_the_one_that_counts() {
    for (program, says) in [
        (HUGO, "date: 01/02/2024\nlastmod: 2024-03-04"),
        (HUGO, "date: 01/02/2024\npublishDate: 2024-03-04"),
        (JEKYLL, "date: 01/02/2024"),
    ] {
        let text = format!("---\n{says}\n---\nHIDDEN\n");
        assert_eq!(shown(program, &[], &text), (false, vec!["01/02/2024".to_owned()]), "{says}");
    }
}

#[test]
fn a_name_that_only_begins_like_a_folder_that_is_left_out_is_not() {
    let page = "---\ntitle: a\n---\nHIDDEN\n";
    assert_eq!(shown(JEKYLL, &[("_config.yml", "exclude: [_post/, 2026]\n")], page), (true, Vec::new()));
}

#[test]
fn a_text_that_is_a_part_of_a_page_is_no_page() {
    let (_, all) = carried(&[
        ("hugo.toml", ""),
        ("content/posts/a/index.md", "one\n"),
        ("content/posts/a/index.fr.md", "un\n"),
        ("content/posts/a/part.md", "HIDDEN\n"),
        ("content/posts/a/more/part.md", "HIDDEN\n"),
        ("content/posts/b.md", "two\n"),
    ]);
    let drafts: Vec<_> = all.drafts.iter().map(ToString::to_string).collect();
    assert_eq!(drafts, ["content/posts/a/more/part.md", "content/posts/a/part.md"]);
}
