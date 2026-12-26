use model::Look;
use strum::VariantArray;

use super::{Font, Script};
use crate::Sheets;

#[test]
fn each_look_sheet_names_exactly_the_fonts_it_serves() {
    let mut missing = Vec::new();
    for look in Look::VARIANTS {
        let sheet = Sheets::look(*look);
        assert_eq!(sheet.matches("url(").count(), Font::of(*look).len(), "{look}");
        missing.extend(Font::of(*look).iter().map(Font::route).filter(|route| !sheet.contains(route.href())));
    }
    assert!(missing.is_empty(), "sheets should name {missing:#?}");
}

#[test]
fn what_a_page_waits_for_is_small() {
    for (script, most) in [(Script::English, 140 << 10), (Script::Latin, 192 << 10)] {
        for look in Look::VARIANTS {
            let first: usize = Font::first(*look, script).map(|font| font.bytes.len()).sum();
            assert!(first < most, "{look} makes a page of {script:?} load {first} bytes of fonts");
        }
    }
}

#[test]
fn a_text_needs_the_least_that_has_its_letters() {
    for (script, texts) in [
        (Script::English, &["", "words\n", "\u{201c}it\u{2019}s\u{201d} 20 \u{d7} 4 \u{20ac}\u{2026} \u{2192} a"][..]),
        (Script::Latin, &["café", "naïve", "\u{2264}", "\u{2191}", "œuf", "café 🎉", "日本 é"]),
    ] {
        for text in texts {
            assert_eq!(Script::of(text), script, "{text}");
        }
    }
}

#[test]
fn an_emoji_needs_no_font_of_ours() {
    assert_eq!(Script::of("yay 🎉"), Script::English);
}

#[test]
fn japanese_needs_no_font_of_ours() {
    assert_eq!(Script::of("日本、かな"), Script::English);
}

#[test]
fn cyrillic_needs_the_rest() {
    assert_eq!(Script::of("привет"), Script::Rest);
}

#[test]
fn greek_needs_the_rest() {
    assert_eq!(Script::of("γειά, café"), Script::Rest);
}

#[test]
fn a_page_names_the_fonts_it_needs_and_then_what_any_other_does() {
    for look in Look::VARIANTS.iter().filter(|look| !Font::of(**look).is_empty()) {
        let (whole, small) = Sheets::look(*look).split_once(".english").unwrap();
        let (english, latin) = small.split_once(".latin").unwrap();
        for name in ["--font-body", "--font-head"] {
            let stack = |text: &str| -> Option<Vec<String>> {
                let (_, rest) = text.split_once(&format!("{name}:"))?;
                Some(rest.split([';', '}']).next()?.split(',').map(|font| font.trim().replace('"', "")).collect())
            };
            let Some(whole) = stack(whole) else { continue };
            let [first, rest, others @ ..] = &whole[..] else { panic!("{look}: {whole:?}") };
            assert_eq!(*rest, format!("{first} Rest"), "{look}");
            let after = |first: String| [&[first], others].concat();
            assert_eq!(stack(latin).unwrap(), after(first.clone()), "{look}");
            assert_eq!(stack(english).unwrap(), after(format!("{first} English")), "{look}");
        }
    }
}
