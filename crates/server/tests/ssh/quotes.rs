//! A curly quote where a value begins is named, with the straight ones to write.

use crate::town::Town;

fn said(name: &str, text: &str) -> String {
    Town::new().ssh("wren", &[name], text.as_bytes()).err
}

#[test]
fn a_curly_quote_where_a_value_begins_is_named() {
    for (name, text) in [
        ("_ink.toml", "look = \u{201c}mono\u{201d}\n"),
        ("/notes/_ink.toml", "title = \u{201c}Notes\u{201d}\n"),
        ("a.md", "---\ntitle: \u{201c}Winter: two\u{201d}\n---\nSnow.\n"),
        ("a.md", "+++\ntitle = \u{201c}Winter\u{201d}\n+++\nSnow.\n"),
        ("a.md", "---\nlook: \u{201c}mono\u{201d}\n---\nSnow.\n"),
        ("_ink.toml", "title = \u{2018}a\u{2019}\n"),
    ] {
        let err = said(name, text);
        let curly = if text.contains('\u{201c}') { "\u{201c}" } else { "\u{2018}" };
        let wanted = format!("{curly} is a curly quote: write a straight one, \" or '");
        assert!(err.contains(&wanted), "{name} {text}: {err}");
    }
}

#[test]
fn curly_quotes_in_a_text_are_its_own() {
    let err = said("a.md", "---\ntitle: He said \u{201c}hi\u{201d}\n---\n\u{201c}Snow\u{201d}: two.\n");
    assert!(!err.contains("curly"), "{err}");
}

#[test]
fn a_curly_quote_further_in_is_not_blamed() {
    for (name, text) in [
        ("_ink.toml", "title = \"Oh, \u{201c}well\u{201d}\" x\n"),
        ("_ink.toml", "title = \"Notes: \u{201c}Foo\n"),
        ("_ink.toml", "look = mono # like: \u{201c}this\u{201d}\n"),
        ("a.md", "---\ntitle: \"Notes = \u{201c}Foo\n---\nSnow.\n"),
    ] {
        let err = said(name, text);
        assert!(!err.contains("curly"), "{name} {text}: {err}");
    }
}

#[test]
fn a_curly_quote_in_a_list_is_named() {
    for (name, text) in [
        ("a.md", "---\ntags:\n  - \u{201c}a: b: c\u{201d}\n---\nSnow.\n"),
        ("a.md", "+++\ntags = [\u{201c}a\u{201d}]\n+++\nSnow.\n"),
    ] {
        let err = said(name, text);
        assert!(err.contains("is a curly quote"), "{name} {text}: {err}");
    }
}

#[test]
fn a_curly_quote_inside_a_string_of_several_lines_is_not_blamed() {
    let err = said("_ink.toml", "title = \"\"\"\nsay = \u{201c}so\\q\n\"\"\"\n");
    assert!(err.contains("_ink.toml:2") && !err.contains("curly"), "{err}");
}
