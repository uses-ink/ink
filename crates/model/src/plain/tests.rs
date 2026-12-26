use proptest::prelude::*;

use super::Plain;

#[test]
fn what_is_typed_in_haste_is_what_was_written_with_care() {
    for (written, typed) in [
        ("Café", "cafe"),
        ("Ǽ", "ae"),
        ("Cafe\u{301}", "cafe"),
        ("Straße", "STRASSE"),
        ("ışık", "IŞIK"),
        ("ışık", "isik"),
        ("İstanbul", "istanbul"),
        ("ΟΔΟΣ", "οδος"),
        ("ＡＢＣ", "abc"),
        ("ﬁn", "fin"),
        ("ｶﾞ", "ガ"),
        ("\u{1112}\u{1161}\u{11ab}", "한"),
        ("Łódź", "lodz"),
        ("Søren", "soren"),
        ("Æble", "aeble"),
        ("œuvre", "oeuvre"),
        ("Đak", "dak"),
        ("ёлка", "елка"),
        ("Їжак", "іжак"),
        ("שָׁלוֹם", "שלום"),
        ("בְּרֵאשִׁ֖ית", "בראשית"),
        ("جَمِيلٌ", "جميل"),
        ("أحمد", "احمد"),
        ("هٰذا", "هذا"),
        ("جمـــيل", "جميل"),
        ("ܫܠܳܡܳܐ", "ܫܠܡܐ"),
        ("٢٠٢٤", "2024"),
        ("२०२४", "2024"),
        ("Haus\u{ad}tür", "haustur"),
        ("می\u{200c}خواهم", "میخواهم"),
        ("क्\u{200d}ष", "क्ष"),
    ] {
        assert_eq!(Plain::of(written), Plain::of(typed), "{written} and {typed}");
    }
    for (one, other) in [
        ("か", "が"),
        ("мой", "мои"),
        ("han", "þan"),
        ("ไก่", "ไก"),
        ("ກ່າ", "ກາ"),
        ("क़लम", "कलम"),
        ("कि", "की"),
        ("क्या", "कया"),
        ("ދިވެހި", "ދވހ"),
        ("ဆုံး", "ဆုံ"),
        ("ᨠ᩵ᩣ", "ᨠᩣ"),
        ("ꤊꤢ꤬", "ꤊꤢ꤫"),
        ("ߞߊ߫", "ߞߊ߬"),
        ("バ", "ハ"),
        ("ハー", "ハ"),
        ("ye\u{640}", "ya"),
    ] {
        assert_ne!(Plain::of(one), Plain::of(other), "a letter of its own");
    }
    assert_eq!(Plain::of("и\u{306}"), Plain::of("Й"));
    assert_eq!(Plain::cased("FÅR Straße a\u{30a}"), "får strasse å");
    assert_eq!(Plain::of("a\nb\u{301}\n\u{c}\nc"), "a\nb\n\u{c}\nc", "line for line");
}

proptest! {
    #[test]
    fn a_text_made_plain_is_that_of_its_parts(text in "\\PC{0,24}|[a-zß-ӿ\u{300}-\u{36f}가-힣ｦ-ﾟ\n ]{0,24}|[\u{591}-\u{6ff}\u{fb1d}-\u{fdff}\u{ad}\u{200b}-\u{200d}]{0,24}|[\u{900}-\u{109f}\u{1100}-\u{11ff}\u{ad}]{0,24}") {
        let plain = Plain::of(&text);
        let parts: String = Plain::parts(&text).map(Plain::of).collect();
        prop_assert_eq!(&parts, &plain);
        prop_assert_eq!(Plain::of(&plain), plain.clone(), "what is plain stays so");
        prop_assert_eq!(Plain::parts(&text).collect::<String>(), text.clone());
        prop_assert_eq!(plain.split('\n').count(), text.split('\n').count());
    }
}
