use super::{carried, texts};
use crate::Engine;

#[test]
fn a_vault_of_obsidian_becomes_a_folder() {
    let note = concat!(
        "---\naliases: [Peaks]\ntags: walks\ncssclass: x\n---\n",
        "[[Lake]] [[lake#Cold water|it]] [[#Up]] ![[a b.png|300]] ![[Lake]] [[nowhere]] ![[a b.png|2 kids]]\n\n",
        "==loud== a == b %%secret\n\nstill%% `[[Lake]] ==x==` $a == b == c$\n\n",
        "| a |\n|---|\n| [[Lake\\|w]] |\n",
    );
    let (engine, carried) = carried(&[
        (".obsidian/app.json", "{}"),
        ("Hills/Ridge.md", note),
        ("Lake.md", "[[Peaks]] [r](Hills/Ridge.md)\n"),
        ("files/a b.png", "png"),
    ]);
    assert_eq!(engine, Engine::Obsidian);
    let texts = texts(&carried);
    let ridge = texts["Hills/Ridge.md"];
    let expected = concat!(
        "[Lake](/Lake.md) [it](/Lake.md#cold-water) [#Up](#up) ![](/files/a%20b.png) [Lake](/Lake.md) nowhere ![2 kids](/files/a%20b.png)\n\n",
        "**loud** a == b  `[[Lake]] ==x==` $a == b == c$\n\n",
        "| a |\n|---|\n| [w](/Lake.md) |\n",
    );
    assert_eq!(ridge, format!("---\ntags:\n- walks\n---\n\n{expected}"));
    assert_eq!(texts["Lake.md"], "[Peaks](/Hills/Ridge.md) [r](/Hills/Ridge.md)\n");
    assert_eq!(carried.keys.into_keys().collect::<Vec<_>>(), ["cssclass"]);
    assert_eq!(carried.loose.into_keys().collect::<Vec<_>>(), ["nowhere"]);
}

#[test]
fn of_two_notes_with_one_name_the_one_nearest_to_the_root_is_meant() {
    let (_, carried) = carried(&[
        (".obsidian/app.json", "{}"),
        ("a/b/Lake.md", "deep\n"),
        ("c/Lake.md", "near\n"),
        ("d/e/Lake.md", "deep\n"),
        ("x.md", "---\npermalink: old/x\ncreated: 2024-03-02\nmodified: 2024-05-06\n---\n[[Lake]]\nx\n"),
    ]);
    let text = texts(&carried)["x.md"];
    assert!(text.ends_with("- /old/x/\n---\n\n[Lake](/c/Lake.md)\\\nx\n"), "{text:?}");
    assert!(!text.contains("date:"), "whose day it is nobody can tell: {text:?}");
    assert_eq!(carried.days.into_keys().collect::<Vec<_>>(), ["created", "modified"]);
    assert_eq!(carried.keys.into_keys().collect::<Vec<_>>(), Vec::<String>::new());
}

#[test]
fn the_settings_of_a_vault_say_what_is_no_note_and_how_a_line_ends() {
    let files = |app| {
        carried(&[
            (".obsidian/app.json", app),
            (".obsidian/templates.json", r#"{"folder": "Forms/", "dateFormat": "YYYY"}"#),
            (".obsidian/daily-notes.json", r#"{"folder": "Days"}"#),
            ("Forms/Walk.md", "---\nday: {{date}}\n---\n"),
            ("Days/2024-05-06.md", "one\ntwo\n"),
            ("Days/2024-05-07.md", "---\ndraft: true\n---\nx\n"),
            ("Formless.md", "x\n"),
        ])
        .1
    };
    let strict = files(r#"{"strictLineBreaks": true, "showLineNumber": true}"#);
    assert_eq!(texts(&strict)["Days/2024-05-06.md"], "one\ntwo\n");
    assert_eq!(strict.lost.iter().map(model::Path::as_str).collect::<Vec<_>>(), ["Forms/Walk.md"]);
    assert_eq!(strict.diary.iter().map(model::Path::as_str).collect::<Vec<_>>(), ["Days/2024-05-06.md"]);
    assert!(strict.files.keys().any(|path| path.as_str() == "Formless.md") && strict.left.is_empty());
    assert_eq!(strict.settings, Vec::<String>::new(), "how it looks to its writer is no loss");
    assert_eq!(texts(&files("{}"))["Days/2024-05-06.md"], "one\\\ntwo\n");
}

#[test]
fn the_title_of_a_callout_is_its_first_words() {
    let note = concat!(
        "> [!tip]- See [[a]]\n> one\n> two\n\n> [!warning]\n> x\n\n> [!info]+\n> y\n\n",
        "- > [!quote] Said\n  > > [!note] In it\n  > > z\n\n`> [!tip] a`\n\n> [!bug|wide] Alone\n",
    );
    let (_, carried) = carried(&[(".obsidian/app.json", ""), ("a.md", note)]);
    let expected = concat!(
        "> [!TIP]\n> **See [a](a.md)**\n>\n> one\\\n> two\n\n> [!warning]\n> x\n\n> **Info**\n>\n> y\n\n",
        "- > **Said**\n  >\n  > > [!NOTE]\n  > > **In it**\n  > >\n  > > z\n\n`> [!tip] a`\n\n> **Alone**\n>\n",
    );
    assert_eq!(texts(&carried)["a.md"], expected);
}

#[test]
fn a_link_in_a_property_or_to_nothing_is_what_it_says() {
    let note = concat!(
        "---\ntags: [\"[[Events]]\", events]\nimage: \"[[b c.jpg]]\"\nmood: b c\n---\n",
        "[[Gone]] [[Gone#Up|there]] ![[All.base]] ![[lost.png|300]] ![[Walk]]\n",
    );
    let files = [(".obsidian/app.json", ""), ("a.md", note), ("in/b c.jpg", "jpg"), ("All.base", "views: []")];
    let (_, carried) = carried(&files);
    let expected =
        "---\nimage: /in/b%20c.jpg\ntags:\n- Events\n- events\n---\n\nGone there All.base ![](lost.png) Walk\n";
    assert_eq!(texts(&carried)["a.md"], expected);
    assert_eq!(carried.loose.into_keys().collect::<Vec<_>>(), ["All.base", "Gone", "Gone#Up", "Walk"]);
}
