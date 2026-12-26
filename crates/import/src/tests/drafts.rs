use site::Front;

use super::{carried, texts};

/// A draft for the program it was written for is none that ink publishes, whatever is wrong with its front matter.
#[test]
fn a_draft_stays_one_however_it_is_said() {
    for text in [
        "---\ndraft: true\n---\nsecret\n",
        "---\ndraft: \"true\"\n---\nsecret\n",
        "---\nDraft: yes\n---\nsecret\n",
        "---\nstatus: draft\n---\nsecret\n",
        "---\nvisibility: private\n---\nsecret\n",
        "---\npublished: no\n---\nsecret\n",
        "---\ndraft: true\nsecret\n",
        "---\rdraft: true\r---\rsecret\r",
        "\u{feff}\u{feff}---\ndraft: true\n---\nsecret\n",
        "---yaml\ndraft: true\n---\nsecret\n",
        "{\n  \"title\": \"A\",\n  \"draft\": true\n}\n\nsecret\n",
        "---\ntitle: A: b: c\ndraft: true\n---\nsecret\n",
    ] {
        for (config, page) in [("hugo.toml", "content/2024-01-01-a.md"), ("_config.yml", "_posts/2024-01-01-a.md")] {
            let (_, carried) = carried(&[(config, ""), (page, text)]);
            let own = texts(&carried)["2024-01-01-a.md"];
            // What cannot be read stays as it was, and ink leaves such a file out.
            let away = Front::held(own) || !carried.unread.is_empty() && *own == *text;
            assert!(away, "{page} {text:?} is published: {own:?}");
        }
    }
}

#[test]
fn a_draft_takes_no_place_from_what_was_to_be_seen() {
    let files = [
        ("_config.yml", "include: [_pages]\n"),
        ("_drafts/a.md", "old\n"),
        ("_pages/a.md", "new\n"),
        ("_drafts/b.md", "b\n"),
    ];
    let (_, carried) = carried(&files);
    assert_eq!(texts(&carried)["a.md"], "---\naliases:\n- /_pages/a.html\n---\n\nnew\n");
    let names = |paths: &[model::Path]| paths.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(
        (names(&carried.lost), names(&carried.drafts)),
        (vec!["_drafts/a.md".into()], vec!["_drafts/b.md".into()])
    );
}

#[test]
fn of_two_alike_the_first_has_the_place() {
    for front in ["", "---\ndraft: true\n---\n"] {
        let (first, second) = (format!("{front}first\n"), format!("{front}second\n"));
        let files = [("hugo.toml", ""), ("content/a.markdown", &*first), ("content/a.md", &*second)];
        let (_, carried) = carried(&files);
        let lost: Vec<_> = carried.lost.iter().map(model::Path::as_str).collect();
        assert_eq!(lost, ["content/a.md"]);
        assert!(texts(&carried)["a.md"].ends_with("first\n"));
    }
}

#[test]
fn what_is_no_draft_is_carried_as_a_page() {
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/a.md", "---\ntitle: A\ndraft: false\n---\nhi\n")]);
    assert_eq!((texts(&carried)["a.md"], carried.unread.len()), ("---\ntitle: A\n---\n\nhi\n", 0));
}
