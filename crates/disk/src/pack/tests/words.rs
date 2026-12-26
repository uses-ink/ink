//! The words of a site, for who searches it.

use std::collections::BTreeMap;
use std::io::Read as _;

use model::{Findable, Look, Masthead, Titled, Worded};
use site::{Library as _, Query, Stint};

use super::super::words::Catalog;
use super::*;

/// The same site, with these words to be found: the route, and the text.
fn worded(mut site: Artifacts, words: &[(&str, &str)]) -> Artifacts {
    let masthead = Masthead {
        address: "https://wren.uses.ink".parse().unwrap(),
        title: "wren".to_owned(),
        look: Look::Quiet,
        lang: None,
        credit: None,
        feed: true,
        icon: None,
        menu: vec![("About".to_owned(), "/about/".parse().unwrap())],
    };
    let page = |&(route, text): &(&str, &str)| {
        let titled = Titled { title: route.to_owned(), date: None, lang: Some("en".parse().unwrap()) };
        let body = Some(Arc::new(format!("{text}\n").into()));
        (route.parse().unwrap(), Worded { titled, head: format!("{route}\n\n").into(), body })
    };
    let pages: BTreeMap<Route, Worded> = words.iter().map(page).collect();
    site.findable = Some(Findable { masthead, pages });
    site
}

/// A site of these pages, each of which says one thing to be found.
fn pages(words: &[(&str, &str)]) -> Artifacts {
    let mut site = Artifacts::within(1 << 30);
    for (route, text) in words {
        site.page(route.parse().unwrap(), (*text).to_owned()).unwrap();
    }
    worded(site, words)
}

fn found(site: &Arc<Published>, typed: &str) -> Vec<String> {
    let words = site.words(u64::MAX).unwrap().unwrap();
    let found = Query::of(typed).find(&words, |_| true).unwrap();
    found.hits.iter().map(|hit| hit.page.to_string()).collect()
}

#[test]
fn what_a_site_says_is_found_in_its_pack_and_only_what_is_new_is_written() {
    let place = Place::new();
    let mut pack = place.pack("a").lasting();
    pack.take(site(&[("/", "one")])).unwrap();
    assert!(place.site("a").unwrap().words(9).unwrap().is_none(), "it is not searched");
    let long = "word ".repeat(9000);
    pack.take(pages(&[("/a/", "Öl"), ("/b/", &long)])).unwrap();
    pack.settle(None).unwrap();
    let (before, held) = (place.site("a").unwrap(), std::fs::metadata(place.file()).unwrap().len());
    assert_eq!((found(&before, "ol"), found(&before, "word")), (vec!["/a/".to_owned()], vec!["/b/".to_owned()]));
    pack.take(pages(&[("/a/", "Fett"), ("/b/", &long)])).unwrap();
    assert!(std::fs::metadata(place.file()).unwrap().len() < held + 4000, "the text, and the lists");
    let after = place.site("a").unwrap();
    assert_eq!((found(&after, "ol"), found(&after, "fett")), (vec![], vec!["/a/".to_owned()]));
    assert_eq!(found(&before, "ol"), ["/a/"], "who still reads the site before finds what it said");
    assert_eq!(after.masthead().unwrap().unwrap().title, "wren");
    let sight = place.sight();
    pack.settle(None).unwrap();
    pack.take(pages(&[("/a/", "Fett"), ("/b/", &long)])).unwrap();
    assert!(!sight.current());
    let sight = place.sight();
    pack.take(pages(&[("/a/", "Fett"), ("/b/", &long)])).unwrap();
    pack.settle(None).unwrap();
    assert!(sight.current(), "the same words are not written again");
}

#[test]
fn the_words_outlast_a_pack_that_is_written_anew() {
    let place = Place::new();
    let mut pack = place.pack("a");
    for letter in ["c", "d", "e", "f", "g"] {
        pack.take(pages(&[("/a/", &letter.repeat(700_000)), ("/b/", "Öl")])).unwrap();
        pack.settle(None).unwrap();
        let live = place.site("b").unwrap();
        assert_eq!((found(&live, "ol"), found(&live, letter)), (vec!["/b/".to_owned()], vec!["/a/".to_owned()]));
        let held = std::fs::metadata(place.file()).unwrap().len();
        assert!(place.names() == ["pack"] && held < 2 * 3 * 710_000 + 2 * Pack::SLACK, "{held}");
    }
}

/// Changes the catalog of the pack there by hand, as a build that was taken over could.
fn forged(place: &Place, forge: impl Fn(&mut serde_json::Value)) {
    let mut list = place.list();
    let words = list.words.as_mut().unwrap();
    let mut pack = File::options().read(true).write(true).open(place.file()).unwrap();
    let mut whole = Vec::new();
    pack.read_to_end(&mut whole).unwrap();
    let (at, len) = (usize::try_from(words.catalog.at).unwrap(), usize::try_from(words.catalog.len).unwrap());
    let mut catalog = serde_json::from_slice(&whole[at..at + len]).unwrap();
    forge(&mut catalog);
    let mut out = Pack::end(&pack).unwrap();
    words.catalog = Pack::add(&mut out, &serde_json::to_vec(&catalog).unwrap()).unwrap();
    let head = list.put(&mut out).unwrap();
    out.flush().unwrap();
    head.put(&pack).unwrap();
}

#[test]
fn a_catalog_that_lists_what_is_no_page_shows_nothing_of_it() {
    let place = Place::new();
    let mut hidden = pages(&[("/a/", "openword"), ("/b/", "otherword")]);
    hidden.put(Route::file("draft"), Media::Html, b"x".to_vec()).unwrap();
    place.pack("a").take(hidden).unwrap();
    assert_eq!(found(&place.site("a").unwrap(), "openword"), ["/a/"]);
    for route in ["/draft", "/nowhere/"] {
        forged(&place, |catalog| {
            let text = catalog["texts"]["/b/"].clone();
            catalog["texts"][route] = text;
        });
    }
    assert_eq!(found(&place.site("a").unwrap(), "otherword"), ["/b/"], "a file that is no page, and none");
    for span in [serde_json::json!([u64::MAX, 9]), serde_json::json!([0, 1_u64 << 40])] {
        forged(&place, |catalog| catalog["texts"]["/b/"]["plain"] = span.clone());
        assert_eq!(found(&place.site("a").unwrap(), "otherword"), Vec::<String>::new(), "past the end");
    }
    let mut pack = place.pack("a");
    pack.take(pages(&[("/a/", "openword"), ("/b/", "otherword")])).unwrap();
    pack.settle(None).unwrap();
    assert_eq!(found(&place.site("a").unwrap(), "otherword"), ["/b/"], "nor is it built on");
    assert_eq!(serde_json::to_value(Catalog::default()).unwrap(), serde_json::json!({ "texts": {} }));
}

#[test]
fn a_search_reads_no_more_than_it_may_and_that_is_the_newest() {
    let place = Place::new();
    let mut site = pages(&[("/a/", "one"), ("/b/", "one"), ("/c/", "one")]);
    let days = ["2024-01-01", "2026-01-01", "2025-01-01"];
    for (page, day) in site.findable.as_mut().unwrap().pages.values_mut().zip(days) {
        page.titled.date = Some(day.parse().unwrap());
    }
    place.pack("a").take(site).unwrap();
    // A head is five bytes, a text four.
    for (most, read) in [
        (27, vec![("/b/", 9), ("/c/", 9), ("/a/", 9)]),
        (26, vec![("/b/", 9), ("/c/", 9), ("/a/", 5)]),
        (18, vec![("/b/", 5), ("/c/", 5), ("/a/", 5)]),
        (14, vec![("/b/", 5), ("/c/", 5)]),
        (4, vec![]),
    ] {
        let words = place.site("a").unwrap().words(most).unwrap().unwrap();
        let stint = Stint::new(&|| true);
        let pages =
            words.pages().map(|(route, _)| (route.to_string(), words.plain(route, &stint).unwrap().unwrap().len()));
        let read: Vec<_> = read.into_iter().map(|(route, len)| (route.to_owned(), len)).collect();
        assert_eq!(pages.collect::<Vec<_>>(), read, "{most}");
    }
}

#[test]
fn a_text_much_longer_than_its_plain_form_is_still_found() {
    let place = Place::new();
    place.pack("a").take(pages(&[("/a/", &["oil ", &"ｗ".repeat(9)].concat())])).unwrap();
    let words = place.site("a").unwrap().words(20).unwrap().unwrap();
    let found = Query::of("oil").find(&words, |_| true).unwrap();
    assert_eq!((found.count, found.hits[0].passage.is_none()), (1, true), "by its title");
}
