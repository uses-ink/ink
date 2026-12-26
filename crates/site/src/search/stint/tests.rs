use std::cell::Cell;

use model::{Plain, Wording};

use super::super::tests::site;
use super::super::{Level, Passage, Query};
use super::Stint;
use crate::host::Limits;

/// A page of so many bytes, of what takes longest to go through, and what is looked for in it.
fn slow(bytes: usize) -> [(String, &'static str); 5] {
    let of = |text: &str| text.repeat(bytes / text.len());
    [
        (of("a"), "a aa aaa aaaa aaaaa aaaaaa b"),
        (of("京"), "京 京京 京京京 京京京京 京京京京京 b"),
        (of("\u{fdfa}"), "صلى b"),
        (of("a\n"), "a b"),
        ("e".to_owned() + &of("\u{301}"), "é b"),
    ]
}

#[test]
fn a_search_whose_time_is_over_leaves_even_the_longest_page_at_once() {
    for (text, typed) in slow(Limits::HOSTED.text) {
        let words = Query::of(typed).plain.unwrap();
        let page = ["\n\n", &text].concat();
        let asked = |work: &dyn Fn(&Stint<'_>) -> bool| {
            let asked = Cell::new(0);
            let over = || {
                asked.set(asked.get() + 1);
                false
            };
            assert!(work(&Stint::new(&over)), "{typed}: it ends with nothing");
            asked.get()
        };
        assert_eq!(asked(&|stint| words.rank(&page, stint).is_none()), 1, "{typed}");
        assert_eq!(asked(&|stint| Passage::of(&words, Level::Inside, &page, &page, stint).is_none()), 1, "{typed}");
        assert_eq!(asked(&|stint| stint.made(&page, Plain::of).is_none()), 1, "{typed}");
    }
    let page = "a".repeat(Limits::HOSTED.text);
    let site = site(&[("/a/", "a", None, &page), ("/b/", "b", None, &page)]);
    let Ok(found) = Query::of("a b").find(&site, |_| false);
    assert_eq!((found.count, found.part), (0, Some((0, 2))), "and it says that it read none to the end");
}

#[test]
fn a_search_looks_at_the_clock_often_within_a_page_and_far_from_always() {
    for (text, typed) in slow(1 << 16) {
        let site = site(&[("/a/", "a", None, &text)]);
        let (words, page) = (Query::of(typed).plain.unwrap(), &site.pages.values().next().unwrap());
        let (plain, typed) = [Wording::plain, Wording::typed].map(|read| read(page.body.as_ref().unwrap())).into();
        let (plain, typed) = (["\n\n", plain].concat(), ["\n\n", typed].concat());
        let asked = Cell::new(0);
        let more = || {
            asked.set(asked.get() + 1);
            true
        };
        let stint = Stint::new(&more);
        assert!(words.rank(&plain, &stint).is_none(), "it lacks a word");
        let ranked = asked.replace(0);
        assert!(ranked >= plain.len() / Stint::WORK && ranked <= plain.len() / 64, "{ranked} in {}", plain.len());
        assert!(stint.made(&typed, Plain::of).is_some_and(|made| made == plain));
        assert!(asked.get() >= typed.len() / 2048 && asked.get() <= typed.len() / 512, "{}", asked.get());
        let ended = Stint::new(&|| false);
        assert!(!ended.ask() && Passage::of(&words, Level::Inside, &plain, &typed, &ended).is_none());
    }
}
