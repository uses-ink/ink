use std::collections::BTreeSet;

use look::Sheets;
use model::{Look, Media, Route};
use scraper::{Html, Selector};
use strum::VariantArray as _;

use super::{built, each, page};
use crate::docs::Docs;
use crate::sheet::Sheet;

#[test]
fn a_command_is_marked_and_copied_without_its_prompt() {
    let site = built();
    let front = page(&site, &Route::home());
    assert!(!each(&front, "code .prompt, .row .prompt", "aria-hidden").is_empty(), "it is seen");
    let text: String = front.root_element().text().collect();
    assert!(!text.contains("$ "), "and is no text");
    for command in each(&front, "button[data-copy]", "data-copy").iter().flat_map(|typed| typed.lines()) {
        assert!(text.contains(command), "what is copied is what is read: {command}");
    }
}

#[test]
fn the_page_sent_on_the_front_page_says_what_was_typed() {
    let site = built();
    let front = page(&site, &Route::home());
    let words = each(&front, "input[data-words]", "value").concat();
    assert!(each(&front, "button[data-copy]", "data-copy").iter().any(|typed| typed.contains(&format!("# {words}"))));
    let sent = each(&front, "[data-rise] iframe", "srcdoc").concat();
    let title = Selector::parse("h1").unwrap();
    let title: String = Html::parse_document(&sent).select(&title).flat_map(|title| title.text()).collect();
    assert_eq!(title.trim(), words);
}

#[test]
fn the_front_page_shows_the_sample_in_every_look_and_runs_one_script() {
    let site = built();
    let front = page(&site, &Route::home());
    let frames = each(&front, "iframe", "srcdoc");
    assert_eq!(frames.len(), Look::VARIANTS.len() + 2, "the one at the top, and the page that is sent");
    assert!(frames.iter().all(|frame| frame.contains("wren") && !frame.contains("<script")));
    assert_eq!(each(&front, "script", "src").len(), 1);
    assert_eq!(each(&front, "[style]", "style"), [""; 0], "the policy lets no inline style through");
    assert_eq!(each(&front, "button[data-copy]", "hidden").len(), 7, "a button nothing listens to is not shown");
}

#[test]
fn who_jumps_over_the_menu_lands_on_the_words() {
    let site = built();
    let find = |css: &str| Selector::parse(css).unwrap();
    let menu = find("nav[aria-label='all docs'], nav[aria-label=docs]");
    let (skip, within, words) = (find("body > a[href='#main']"), find("#main nav[aria-label*=docs]"), find("#main h1"));
    let pages = site.iter().filter(|(_, file)| file.media == Media::Html).map(|(route, _)| (route, page(&site, route)));
    let pages: Vec<_> = pages.filter(|(_, page)| page.select(&menu).next().is_some()).collect();
    assert!(pages.len() > Docs::TREE.len(), "the docs have menus");
    for (route, page) in pages {
        assert!(page.select(&skip).next().is_some() && page.select(&words).next().is_some(), "{route}");
        assert!(page.select(&within).next().is_none(), "{route}: what is jumped over is not jumped to");
    }
}

#[test]
fn what_waits_to_be_seen_is_on_paper_and_is_read_out_all_the_same() {
    let sheet = Sheet::text();
    let (_, waits) = sheet.split_once("[data-motion]").unwrap();
    let before = &sheet[..sheet.len() - waits.len() - "[data-motion]".len()];
    assert!(
        before.trim_end().ends_with('{') && before.trim_end().trim_end_matches([' ', '{']).ends_with("@media screen")
    );
    let (_, yet) = sheet.split_once("[data-yet]").unwrap();
    assert!(!yet.split('}').next().unwrap().contains("visibility"), "what is hidden so is read to nobody");
}

/// The classes a sheet speaks of.
fn classes(sheet: &str) -> BTreeSet<&str> {
    let names = sheet.split('.').skip(1).map(|rest| {
        let end = rest.find(|sign: char| !(sign.is_ascii_alphanumeric() || sign == '-')).unwrap_or(rest.len());
        &rest[..end]
    });
    names.filter(|name| name.starts_with(|sign: char| sign.is_ascii_alphabetic())).collect()
}

#[test]
fn inks_own_pages_share_these_classes_with_a_writers_text_and_no_others() {
    let own = Sheet::text().replace(Sheets::code(), "");
    let both: Vec<_> = classes(&own).intersection(&classes(Sheets::structure())).copied().collect();
    // The docs have both sheets. `end`, `top` and `wide` are drawn anew there, the other two are in no text of theirs.
    assert_eq!(both, ["end", "line", "name", "top", "wide"]);
    // What the foot of a writer's page holds is drawn by its class, for theirs has a paragraph too.
    assert!(!Sheets::structure().contains(".end>p"));
}

#[test]
fn the_front_page_asks_early_only_for_what_a_frame_wears() {
    let site = built();
    let front = page(&site, &Route::home());
    let early = each(&front, "link[as=style]", "href");
    assert_ne!(early, [""; 0]);
    let frames = each(&front, "iframe", "srcdoc").concat();
    for sheet in early {
        assert!(frames.contains(sheet), "no frame asks for {sheet}");
    }
}
