use model::Look;
use strum::VariantArray;
use unspliced::html;

use super::{GUTTER, NARROW, Sheets};

#[test]
fn a_code_block_and_its_title_read_from_the_left() {
    assert!(Sheets::structure().contains(".listing{margin:1.5rem 0;direction:ltr}"), "{}", Sheets::structure());
}

#[test]
fn a_picture_is_bounded_wherever_it_stands() {
    // Not `article img`: the home page's words and the footer are in no article.
    assert!(Sheets::structure().contains("}img{max-width:100%"), "{}", Sheets::structure());
}

#[test]
fn a_tile_with_no_picture_is_still_a_box() {
    assert!(Sheets::structure().contains(".tiles a:not(:has(img)){"), "{}", Sheets::structure());
}

#[test]
fn each_sheet_declares_the_measure_and_gutter_pictures_are_sized_by() {
    let bare = |text: &str| text.split_whitespace().collect::<String>();
    for look in Look::VARIANTS {
        let declared = bare(&format!("--measure: {}rem", Sheets::measure(*look)));
        assert!(bare(Sheets::look(*look)).contains(&declared), "{look} does not declare {declared}");
        let size = Sheets::look(*look).split("--size:").nth(1).and_then(|rest| rest.split("rem").next()).unwrap();
        let size: f64 = size.trim().parse().unwrap();
        assert!((size * 1000.0 - f64::from(Sheets::scale(*look))).abs() < 1.0, "{look} has a --size of {size}");
    }
    for (says, gutter) in [("padding-inline: ", GUTTER), ("body { padding: ", NARROW)] {
        let half = f64::from(i32::try_from(gutter.thousandths()).unwrap()) / 2000.0;
        assert!(bare(Sheets::structure()).contains(&bare(&format!("{says}{half}rem"))), "the gutter moved from {half}");
    }
}

#[test]
fn a_browser_is_told_how_wide_a_picture_is_in_every_look() {
    let told = |sizes| html! { source sizes=(sizes); }.to_string();
    for (look, narrow, least, wide, page) in [
        (Look::Quiet, 2.25, 42.75, 39.375, 3.375),
        (Look::Plain, 2.0, 33.0, 30.0, 3.0),
        (Look::Mono, 1.9, 41.8, 38.95, 2.85),
        (Look::Magazine, 2.4, 40.8, 37.2, 3.6),
        (Look::Gallery, 2.126, 76.536, 73.347, 3.189),
        (Look::Crayon, 2.25, 42.75, 39.375, 3.375),
    ] {
        let phone = format!("(max-width:40rem) calc(100vw - {narrow}rem)");
        let wanted = |least: f64, wide: f64| {
            format!("<source sizes=\"{phone}, (min-width:{least}rem) {wide}rem, calc(100vw - {page}rem)\">")
        };
        assert_eq!(told(Sheets::sizes(look)), wanted(least, wide), "{look}");
        let tiles = (look == Look::Gallery).then(|| wanted(48.898, 24.449));
        assert_eq!(Sheets::tiles(look).map(told), tiles, "the tiles of {look}");
        let lead = (look == Look::Gallery).then(|| wanted(64.0, 47.835));
        assert_eq!(Sheets::lead(look).map(told), lead, "the lead of {look}");
    }
}

#[test]
fn paper_is_white_in_every_look() {
    let paper = super::print::sheet::SHEET.text();
    assert!(paper.contains("--bg:#ffffff;--fg:#000000;"), "{paper}");
    for look in Look::VARIANTS {
        assert_eq!(Sheets::look(*look).strip_prefix(Sheets::own(*look)), Some(paper), "{look}: paper comes last");
        assert!(!Sheets::own(*look).contains("@media print"), "{look}: what paper is like has one home");
    }
    assert!(!Sheets::structure().contains("@media print"), "a look comes after it, and would win");
}

#[test]
fn a_note_that_warns_looks_so_in_every_look() {
    for look in Look::VARIANTS {
        let own = Sheets::own(*look);
        let quote = own.split("blockquote{").nth(1).and_then(|rest| rest.split('}').next()).unwrap_or_default();
        // A look that takes the bar from a quote gives a note its own again: the bar has the colour that tells.
        let barred = !quote.contains("border-inline-start:none") || own.contains("border-inline-start-style:solid");
        assert!(barred, "{look}");
    }
}
