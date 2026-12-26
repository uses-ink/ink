//! Any text at all, and formulas grown from the grammar.

use model::math::Notation;
use proptest::prelude::*;

use crate::{Fault, read};

/// Text made of what means something in either language, and of what does not.
fn pieces() -> impl Strategy<Value = String> {
    let latex = prop::sample::select(crate::latex::names().collect::<Vec<_>>()).prop_map(|name| format!("\\{name}"));
    let typst = prop::sample::select(crate::typst::names().collect::<Vec<_>>()).prop_map(str::to_owned);
    let marks = prop::sample::select(vec![
        "{",
        "}",
        "[",
        "]",
        "(",
        ")",
        "^",
        "_",
        "'",
        "&",
        "\\\\",
        "/",
        "/*",
        "//",
        "\"",
        "#",
        "$",
        "%",
        ",",
        ";",
        ":",
        ".",
        "|",
        "||",
        "1",
        "2.5",
        "1em",
        "red",
        "matrix",
        "lcr",
        " ",
        "\n",
        "é",
        "e\u{301}",
        "\u{200d}",
        "👩‍👩‍👧",
        "delim:",
        "#none",
        "\\u{41}",
        "\\",
        "-->",
        "\0",
    ]);
    let piece = prop_oneof![3 => latex, 3 => typst, 4 => marks.prop_map(str::to_owned), 1 => "\\PC{0,3}"];
    prop::collection::vec(piece, 0..40).prop_map(|pieces| pieces.concat())
}

/// A formula that is right in both languages, and the letters in it.
fn sound() -> impl Strategy<Value = (String, String)> {
    let leaf = prop::sample::select(vec!["a", "b", "x", "1", "23"]);
    let leaf = leaf.prop_map(|text| (text.to_owned(), text.to_owned()));
    leaf.prop_recursive(4, 40, 3, |inner| {
        let two = (inner.clone(), inner.clone());
        prop_oneof![
            two.clone().prop_map(|((a, x), (b, y))| (format!("\\frac{{{a}}}{{{b}}}"), format!("frac({x}, {y})"))),
            two.clone().prop_map(|((a, x), (b, y))| (format!("{{{a}}}_{{{b}}}"), format!("({x})_({y})"))),
            two.clone().prop_map(|((a, x), (b, y))| (format!("{a} + {b}"), format!("{x} + {y}"))),
            two.prop_map(|((a, x), (b, y))| (format!("{a} = {b}"), format!("{x} = {y}"))),
            inner.prop_map(|(a, x)| (format!("\\sqrt{{{a}}}"), format!("sqrt({x})"))),
        ]
    })
}

proptest! {
    #[test]
    fn any_text_is_read_or_refused_at_a_place_in_it(text in pieces()) {
        for notation in [Notation::Latex, Notation::Typst] {
            if let Err(Fault { at, .. }) = read(notation, &text, 32) {
                prop_assert!(at.start < at.end || at.start == text.len(), "{:?} of {:?}", at, text);
                prop_assert!(text.get(at.clone()).is_some(), "{:?} of {:?}", at, text);
            }
        }
    }

    #[test]
    fn what_is_read_is_read_the_same_with_room_around_it(text in pieces()) {
        for notation in [Notation::Latex, Notation::Typst] {
            if let Ok(parts) = read(notation, &text, 32) {
                prop_assert_eq!(read(notation, &format!(" {text}"), 32), Ok(parts));
            }
        }
    }

    #[test]
    fn more_room_to_nest_never_changes_what_is_read(text in pieces()) {
        for notation in [Notation::Latex, Notation::Typst] {
            if let Ok(parts) = read(notation, &text, 12) {
                prop_assert_eq!(read(notation, &text, 64), Ok(parts));
            }
        }
    }

    #[test]
    fn a_sound_formula_is_read_in_both_languages((latex, typst) in sound()) {
        prop_assert!(read(Notation::Latex, &latex, 64).is_ok(), "{}", latex);
        prop_assert!(read(Notation::Typst, &typst, 64).is_ok(), "{}", typst);
    }
}
