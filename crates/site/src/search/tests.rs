use std::collections::BTreeMap;
use std::sync::Arc;

use model::{Findable, Look, Masthead, Route, Titled, Worded};

use super::{Level, Query, Step, Stint};
use crate::Search;

/// A site of these pages: the address, the title, the day, and the text.
pub(super) fn site(pages: &[(&str, &str, Option<&str>, &str)]) -> Findable {
    let worded = |&(route, title, date, text): &(&str, &str, Option<&str>, &str)| {
        let titled = Titled { title: title.to_owned(), date: date.map(|date| date.parse().unwrap()), lang: None };
        let head = format!("{title}\n{}\n", date.unwrap_or_default()).into();
        (route.parse::<Route>().unwrap(), Worded { titled, head, body: Some(Arc::new(text.to_owned().into())) })
    };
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
    Findable { masthead, pages: BTreeMap::from_iter(pages.iter().map(worded)) }
}

fn found(typed: &str, site: &Findable) -> Vec<String> {
    let Ok(found) = Query::of(typed).find(site, |_| true);
    found.hits.iter().map(|hit| hit.page.to_string()).collect()
}

#[test]
fn a_word_is_found_however_it_is_typed_and_says_how() {
    use Level::{Begins, Inside, Whole};
    let level = |typed: &str, text: &str| {
        Query::of(typed).plain?.rank(&["\n\n", &model::Plain::of(text)].concat(), &Stint::new(&|| true)).map(|(l, _)| l)
    };
    for (typed, text, how) in [
        ("cafe", "im Café.", Some(Whole)),
        ("CAFÉ", "a cafe", Some(Whole)),
        ("strasse", "die Straße", Some(Whole)),
        ("ışık", "IŞIK", Some(Whole)),
        ("bike", "two bikes", Some(Begins)),
        ("art", "the start", Some(Inside)),
        ("art", "the start of art", Some(Whole)),
        ("bahn", "Eisenbahn", Some(Inside)),
        ("京都", "東京都に行く", Some(Whole)),
        ("ไทย", "ภาษาไทยง่าย", Some(Whole)),
        ("서울", "서울에서", Some(Begins)),
        ("don't", "I don\u{2019}t", Some(Whole)),
        ("bar", "self.bar()", Some(Whole)),
        ("read_file", "fn read_file(at)", Some(Whole)),
        ("file", "fn read_file(at)", Some(Whole)),
        ("read file", "__read_files__", Some(Begins)),
        ("Donaudampfschiff", "Donau\u{ad}dampf\u{ad}schiff", Some(Whole)),
        ("haus\u{ad}tür", "die Haustür", Some(Whole)),
        ("جميل", "بيت جَمِيل", Some(Whole)),
        ("احمد", "قال أحمد", Some(Whole)),
        ("2024", "عام ٢٠٢٤", Some(Whole)),
        ("ไก", "ไก่", Some(Begins)),
        ("c", "in c++ and rust", Some(Whole)),
        ("\"bottom, bracket\"", "the bracket at the bottom", Some(Whole)),
        ("ＡＢＣ", "abc", Some(Whole)),
        ("bracket oil", "a bracket", None),
        ("&&", "a && b", None),
        ("lodz", "aus Łódź", Some(Whole)),
        ("soren aeble", "Søren, Æbler", Some(Begins)),
        ("b", "a brake", Some(Begins)),
        ("aa a", "aab a", Some(Begins)),
        ("", "a", None),
    ] {
        assert_eq!(level(typed, text), how, "{typed} in {text}");
    }
}

#[test]
fn the_better_page_goes_first() {
    let first = |typed: &str, better: (&str, &str, Option<&str>, &str), other: (&str, &str, Option<&str>, &str)| {
        assert_eq!(found(typed, &site(&[better, other])), [better.0, other.0], "{typed}");
    };
    let old = Some("2019-01-01");
    first("oil", ("/z/", "z", old, "oil\n"), ("/a/", "a", Some("2026-01-01"), "oily\n"));
    first("oil", ("/z/", "oil", old, "x\n"), ("/a/", "a", Some("2026-01-01"), "oil\n"));
    first("oil", ("/z/", "z", Some("2026-01-01"), "oil\n"), ("/a/", "a", old, "oil\n"));
    first("oil", ("/z/", "z", old, "oil\n"), ("/a/", "a", None, "oil\n"));
    first("oil", ("/z/", "a", None, "oil\n"), ("/a/", "z", None, "oil\n"));
    first("oil chain", ("/z/", "z", old, "oil, chain\n"), ("/a/", "oil", old, "chains\n"));
}

#[test]
fn a_mark_that_was_typed_puts_the_page_that_has_it_first() {
    let new = Some("2026-01-01");
    let pages = |text| site(&[("/new/", "n", new, "far, dormir\n"), ("/old/", "o", None, text)]);
    assert_eq!(found("får", &pages("ett Får\n")), ["/old/", "/new/"]);
    assert_eq!(found("FA\u{30a}R", &pages("ett får\n")), ["/old/", "/new/"], "however the mark is written");
    assert_eq!(found("far", &pages("ett får\n")), ["/new/", "/old/"], "without one nobody asked for it");
    assert_eq!(found("får", &pages("ett fårskinn\n")), ["/new/", "/old/"], "a whole word is still better");
}

#[test]
fn a_name_with_a_low_line_is_found_by_it_and_by_its_parts() {
    let new = Some("2026-01-01");
    let both =
        site(&[("/code/", "c", None, "fn read_file\n"), ("/prose/", "p", new, "I read a letter from the file\n")]);
    assert_eq!(found("read_file", &both), ["/prose/", "/code/"], "the newest first, and neither is left out");
}

#[test]
fn a_search_without_more_time_says_how_many_of_the_newest_it_looked_at() {
    let day = |n: usize| ["2020-01-01", "2023-01-01", "2026-01-01"][n];
    let site = site(&[
        ("/a/", "a", Some(day(0)), "oil\n"),
        ("/b/", "b", Some(day(2)), "oil\n"),
        ("/c/", "c", Some(day(1)), "oil\n"),
    ]);
    let part = |pages: usize, show: bool| {
        let asked = std::cell::Cell::new(1);
        let more = move |step| if step == Step::Look { asked.replace(asked.get() + 1) < pages } else { show };
        let page = Search::of(&site.masthead).answer(&Query::of("oil"), &site, &more).unwrap();
        (page.contains("Only the newest"), page.contains("2 of 3"), page.contains("<strong>"), page.contains("/a/"))
    };
    assert_eq!(part(2, true), (true, true, true, false));
    assert_eq!(part(9, false), (false, false, false, true), "and shows titles alone when only that is left");
}

#[test]
fn words_inside_others_are_shown_when_there_are_no_better() {
    let start = ("/start/", "start", None, "a start\n");
    let site = |more: &[_]| site(&[&[start], more].concat());
    assert_eq!(found("art", &site(&[])), ["/start/"]);
    let Ok(both) =
        Query::of("art").find(&site(&[("/art/", "art", None, "")]), |_| true).map(|found| (found.count, found.inside));
    assert_eq!(both, (1, false));
}

#[test]
fn a_passage_is_as_it_was_typed_and_within_a_line() {
    let long = "word ".repeat(40);
    let text = format!("Oil first.\nStraße, {long}the Öl and the Straße {long}\n\u{c}\noil in a picture\n");
    let site = site(&[("/a/", "a", None, &text)]);
    let passage =
        |typed: &str| Query::of(typed).find(&site, |_| true).map(|found| found.hits[0].passage.clone()).unwrap();
    let both = passage("strasse ol").unwrap();
    let words: Vec<&str> = both.parts.iter().filter(|(found, _)| *found).map(|(_, text)| text.as_str()).collect();
    assert_eq!((words, both.cut, both.shown), (vec!["Straße"], (false, true), true));
    assert!(both.text().starts_with("Straße, word word") && both.text().ends_with("word"), "{both:?}");
    let one = passage("öl").unwrap();
    assert_eq!(one.cut, (true, true));
    assert!(one.text().starts_with("word") && one.text().contains("the Öl and the Straße word"), "{one:?}");
    assert!(!passage("picture").unwrap().shown);
}

#[test]
fn what_is_typed_is_shown_as_text_and_cut() {
    let site = site(&[("/a/", "A <b>bold</b> one", Some("2024-03-03"), "a & \"b\" <i>\n")]);
    let page = |asked: &str| Search::of(&site.masthead).answer(&Query::asked(Some(asked)), &site, |_| true).unwrap();
    let hostile = page("q=%22%3E%3Cscript%3Ealert(1)%3C/script%3E");
    assert!(!hostile.contains("<script") && hostile.contains("&lt;script"), "{hostile}");
    assert!(page("q=%C3").contains('\u{fffd}'), "half a letter");
    assert!(page("q=bold").contains("A &lt;b&gt;bold&lt;/b&gt; one"));
    let long = format!("q={}", "a".repeat(10_000));
    assert!(
        !page(&long).contains(&"a".repeat(Query::LETTERS + 1)) && page(&long).contains(&"a".repeat(Query::LETTERS))
    );
    assert!(!page("p=1&q=").contains("Nothing found"), "nothing typed");
    insta::assert_snapshot!(page("q=one"));
}
