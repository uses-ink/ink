use jiff::civil::date;
use model::Lang;
use strum::VariantArray as _;

use super::{Tongue, Words};

fn words(tag: &str) -> &'static Words {
    Words::of(Some(&tag.parse::<Lang>().unwrap()))
}

#[test]
fn every_language_is_the_one_its_tag_names() {
    for tongue in Tongue::VARIANTS {
        assert_eq!(words(&tongue.to_string()).tongue, *tongue);
    }
    assert_eq!(words("fr-CH").tongue, Tongue::French);
    assert_eq!((words("pt-BR").sections, words("pt-PT").sections), ("Seções", "Secções"));
    assert_eq!(Words::of(None).tongue, Tongue::English);
}

#[test]
fn a_day_is_written_as_its_language_writes_it() {
    let day = date(2026, 12, 1);
    let said = [
        ("en", "December 1, 2026", "Dec 1"),
        ("fr", "1er décembre 2026", "1er déc."),
        ("de", "1. Dezember 2026", "1. Dez."),
        ("es", "1 de diciembre de 2026", "1 dic"),
        ("ja", "2026-12-01", "12-01"),
    ];
    for (tag, full, brief) in said {
        assert_eq!((words(tag).day(day), words(tag).brief(day)), (full.to_owned(), brief.to_owned()), "{tag}");
    }
}

#[test]
fn a_language_ink_does_not_speak_has_english_words() {
    assert_eq!((words("ja").tongue, words("ja").older), (Tongue::English, "Older"));
    assert_ne!(words("ja").key(), words("en").key());
}
