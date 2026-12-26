use model::{Card, Look};
use strum::VariantArray as _;

use super::Easel;

fn card(title: &str, name: &str, look: Look) -> Card {
    Card::new(title, name, look)
}

#[test]
fn each_look_has_a_card_of_the_size_it_says() {
    let mut easel = Easel::default();
    let mut all = Vec::new();
    for look in Look::VARIANTS {
        let png = easel.draw(&card("Gear ratios, and why they matter", "wren", *look)).unwrap();
        let drawn = image::load_from_memory(&png).unwrap();
        assert_eq!((drawn.width(), drawn.height()), (Card::SIZE.0.into(), Card::SIZE.1.into()));
        assert!(png.len() < 100_000, "{look} takes {} bytes", png.len());
        all.push(png);
    }
    all.sort();
    all.dedup();
    assert_eq!(all.len(), Look::VARIANTS.len(), "each is another");
}

#[test]
fn there_is_none_when_the_fonts_lack_a_letter() {
    let mut easel = Easel::default();
    for title in ["\u{6f22}\u{5b57}", "\u{1f389}", "\u{5e9}\u{5dc}\u{5d5}\u{5dd}"] {
        assert_eq!(easel.draw(&card(title, "wren", Look::Quiet)), None, "{title}");
    }
    assert!(easel.draw(&card("\u{17d}lu\u{165}ou\u{10d}k\u{fd} k\u{16f}\u{148}", "wren", Look::Quiet)).is_some());
}

#[test]
fn an_emoji_is_left_off_a_card_and_the_rest_drawn() {
    let mut easel = Easel::default();
    let mut drawn = |title: &str| easel.draw(&card(title, "wren \u{1f6b2}", Look::Quiet));
    let plain = drawn("party");
    assert!(plain.is_some());
    assert_eq!(drawn("party \u{1f389}"), plain);
    assert_eq!(drawn("\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} party \u{1f1e8}\u{1f1ed}"), plain);
}

#[test]
fn a_title_too_long_is_cut_and_what_is_past_the_cut_changes_nothing() {
    let mut easel = Easel::default();
    let mut drawn = |title: &str| easel.draw(&card(title, "wren", Look::Mono)).unwrap();
    let long = "a word after another ".repeat(40);
    assert_eq!(drawn(&long), drawn(&format!("{long} and more")));
    assert_ne!(drawn(&"x".repeat(300)), drawn("x"));
    // The narrowest letters there are fill a card before the longest title ends.
    let narrow = "i ".repeat(Card::LONGEST);
    assert_eq!(drawn(&narrow), drawn(&format!("{narrow}i")));
}

#[test]
fn a_card_is_the_same_whatever_was_drawn_before_it() {
    let mut used = Easel::default();
    for look in Look::VARIANTS {
        for title in ["Gear ratios", "Bread", "Gear ratios, and why they matter"] {
            let card = card(title, "wren", *look);
            assert_eq!(used.draw(&card), Easel::default().draw(&card), "{look}: {title}");
        }
    }
}
