use insta_cmd::assert_cmd_snapshot;

use super::Place;

#[test]
fn an_import() {
    let place = Place::new();
    let old = place.path().join("old");
    std::fs::create_dir_all(old.join("_posts")).unwrap();
    std::fs::write(old.join("_config.yml"), "title: gears\n").unwrap();
    std::fs::write(old.join("_posts/2026-01-02-hi.md"), "---\nlayout: post\n---\nhi\n").unwrap();
    assert_cmd_snapshot!("import", place.ink(&["import", "old", "blog"]));
    assert_eq!(std::fs::read_to_string(place.path().join("blog/_ink.toml")).unwrap(), "title = \"gears\"\n");
    assert_cmd_snapshot!("import-taken", place.ink(&["import", "old", "blog"]));
    assert_cmd_snapshot!("import-unknown", place.ink(&["import", "notes", "other"]));
    std::fs::write(old.join("_config.yml"), "a: b: c\n").unwrap();
    let done = place.ink(&["import", "old", "bare"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(said.contains("_config.yml has a mistake: none of its settings came"), "{said}");
    // The writings that stay behind come first, and nothing is a success that brought none.
    std::fs::rename(old.join("_posts/2026-01-02-hi.md"), old.join("LICENSE.md")).unwrap();
    std::fs::write(old.join("_config.yml"), "theme: x\n").unwrap();
    std::fs::write(old.join("b.mdx"), "hi\n").unwrap();
    std::fs::write(old.join("LICENSE.md"), "mine\n").unwrap();
    assert_cmd_snapshot!("import-none", place.ink(&["import", "old", "none"]));
    assert_cmd_snapshot!("import-inside", place.ink(&["import", "old", "old/blog"]));
    assert!(!old.join("blog").exists(), "what is imported is left as it is");
}

/// Its settings are where a scan does not look.
#[test]
fn an_import_of_a_vault() {
    let place = Place::new();
    let vault = place.path().join("vault");
    for (name, text) in [
        (".obsidian/app.json", "{\"strictLineBreaks\": true}"),
        (".obsidian/templates.json", "{\"folder\": \"Forms\"}"),
        (".obsidian/daily-notes.json", "{\"folder\": \"Days\"}"),
        ("Forms/Walk.md", "{{date}}\n"),
        ("Days/2026-01-02.md", "one\ntwo\n"),
        ("Hills.md", "---\ncreated: 2026-01-02\n---\n[[Lake]] {% map %}\n"),
    ] {
        let path = vault.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    assert_cmd_snapshot!("import-vault", place.ink(&["import", "vault", "blog"]));
    assert_eq!(std::fs::read_to_string(place.path().join("blog/Days/2026-01-02.md")).unwrap(), "one\ntwo\n");
}

/// What nobody knows is around words may be there to hide them.
#[test]
fn what_an_import_cannot_read_is_on_no_page() {
    let place = Place::new();
    let posts = place.path().join("old/content/posts");
    std::fs::create_dir_all(&posts).unwrap();
    std::fs::write(place.path().join("old/hugo.toml"), "title = \"gears\"\n").unwrap();
    let locked =
        "---\ntitle: hello\ndate: 2026-01-02\n---\n{{< encryptor \"hunter2\" >}}\nvery private\n{{< /encryptor >}}\n";
    std::fs::write(posts.join("locked.md"), locked).unwrap();
    std::fs::write(posts.join("soon.md"), "---\ndate: 01/02/2026\n---\nhi\n").unwrap();
    std::fs::write(posts.join("open.md"), "---\ndate: 2026-01-03\n---\neverybody\n").unwrap();
    std::fs::write(posts.join("part.md"), "---\ndate: 2026-01-04\n---\n<p hidden>very private</p>\n").unwrap();
    std::fs::create_dir(posts.join("later")).unwrap();
    std::fs::write(posts.join("later/_index.md"), "---\ntitle: later\ncascade:\n  draft: true\n---\n").unwrap();
    for name in ["a", "b"] {
        std::fs::write(posts.join(format!("later/{name}.md")), "very private\n").unwrap();
    }
    assert_cmd_snapshot!("import-doubted", place.ink(&["import", "old", "blog"]));
    let own = std::fs::read_to_string(place.path().join("blog/posts/locked.md")).unwrap();
    assert!(
        own.ends_with("\n{{< encryptor \"hunter2\" >}}\nvery private\n{{< /encryptor >}}\n"),
        "nothing is lost: {own}"
    );
    let built = place.ink(&["build", "blog", "-o", "site", "--address", "https://wren.test"]).output().unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let mut folders = vec![place.path().join("site")];
    let mut seen = false;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let bytes = std::fs::read(&path).unwrap();
            let held = |words: &str| bytes.windows(words.len()).any(|part| part == words.as_bytes());
            assert!(!held("hunter2") && !held("very private") && !held("encryptor"), "{}", path.display());
            seen |= held("everybody");
        }
    }
    assert!(seen, "what is for everybody is there");
}

/// Whoever imports a folder may not have written it. What steers a terminal is taken out on the way into a pipe, as here,
/// and is not on the way to a terminal: so each has to be spelled out.
#[test]
fn a_name_in_an_import_does_not_steer_the_terminal() {
    let place = Place::new();
    let posts = place.path().join("old/content/posts");
    std::fs::create_dir_all(&posts).unwrap();
    std::fs::write(place.path().join("old/hugo.toml"), "title = \"gears\"\n\"\\u001b[2Jset\" = 1\n").unwrap();
    std::fs::write(posts.join("a.md"), "---\ndate: 2026-01-02\n\"\\e[2Jkey\": 1\n---\nhi\n").unwrap();
    std::fs::write(posts.join("b.md"), "---\ndate: \"\\e[2Jsoon\"\n---\nhi\n").unwrap();
    let done = place.ink(&["import", "old", "blog"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    for name in ["set", "key", "soon"] {
        assert!(said.contains(&format!("\\u{{1b}}[2J{name}")), "{name} is spelled out: {said}");
    }
}
