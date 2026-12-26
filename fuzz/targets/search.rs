#![no_main]
//! Any bytes as what is typed into the field of a site, and as the words of its pages.

#![expect(clippy::unwrap_used, reason = "a target: a panic is what it finds")]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use model::{Findable, Titled, Worded};
use site::{Query, Search};

fuzz_target!(|request: (&str, &str, &str)| {
    let (asked, title, text) = request;
    let titled = Titled { title: title.replace('\n', " "), date: None, lang: None };
    let head = format!("{}\n\n", titled.title).into();
    let body = Some(Arc::new(format!("{text}\n").into()));
    let masthead = serde_json::json!({
        "address": "https://wren.uses.ink", "title": "wren", "look": "quiet", "lang": null, "credit": null,
        "feed": false, "icon": null, "menu": [],
    });
    let masthead = serde_json::from_value(masthead).unwrap();
    let findable = Findable { masthead, pages: [("/a/".parse().unwrap(), Worded { titled, head, body })].into() };
    let query = Query::asked(Some(asked));
    let Ok(page) = Search::of(&findable.masthead).answer(&query, &findable, |_| true);
    assert!(!page.contains("<script"), "{page}");
    let Ok(found) = query.find(&findable, |_| true);
    for passage in found.hits.iter().filter_map(|hit| hit.passage.as_ref()) {
        assert!(!passage.text().contains('\n') && text.contains(&passage.text()), "{passage:?}");
    }
});
