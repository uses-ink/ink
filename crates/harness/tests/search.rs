//! What a search of a site finds, and what it never does.

#![cfg(test)]

use ink_harness::{Case, View};
use model::Findable;
use percent_encoding::percent_decode_str;
use site::{Query, Search};

/// Every result: where it leads, its title and what is said of it.
fn hits(findable: &Findable, typed: &str) -> Vec<String> {
    let Ok(found) = Query::of(typed).find(findable, |_| true);
    found.hits.iter().map(|hit| hit.page.to_string()).collect()
}

#[test]
fn a_stranger_finds_nothing_that_is_not_public() {
    let case = Case::new("search of what is not public")
        .file("a.md", "# A\n\nopenword\n")
        .file("draft.md", "---\ndraft: true\n---\n# D\n\ndraftword\n")
        .file("2026-12-25-later.md", "# L\n\nlaterword\n")
        .file("_ideas.md", "# I\n\nideaword\n")
        .file("_private/b.md", "# B\n\nprivateword\n")
        .file("key.md", "# K\n\nkeyword\n\n-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7\n-----END PRIVATE KEY-----\n")
        .file("gone.md", "# G\n\ngoneword\n")
        .file("_footer.md", "footerword\n")
        .file("_404.md", "# lost\n\nlostword\n")
        .host(|plan| {
            plan.set("now", "2026-12-24T12:00:00Z");
            plan.set("secret", "7");
        });
    let built = case.build();
    let kept = |built: &ink_harness::Outcome<_>| built.built().artifacts.findable.clone().unwrap();
    let findable = kept(&built);
    for (typed, found) in [
        ("openword", vec!["/a/"]),
        ("goneword", vec!["/gone/"]),
        ("draftword", vec![]),
        ("laterword", vec![]),
        ("ideaword", vec![]),
        ("privateword", vec![]),
        ("keyword", vec![]),
        ("footerword", vec![]),
        ("lostword", vec![]),
    ] {
        assert_eq!(hits(&findable, typed), found, "{typed}");
    }
    let next = built.then().remove("gone.md").host(|plan| plan.set("now", "2026-12-25T00:00:00Z")).build();
    let findable = kept(&next);
    assert_eq!((hits(&findable, "goneword"), hits(&findable, "laterword")), (vec![], vec!["/later/".to_owned()]));
}

#[test]
fn the_address_a_reply_goes_to_is_drawn_and_not_found() {
    let case = Case::new("search beside a mail address").file("_ink.toml", "me = [\"wren@post.example\"]\n");
    let built = case.file("2026-01-01-a.md", "# A\n\nopenword\n").build();
    let page = String::from_utf8(built.served("/a/").bytes.to_vec()).unwrap();
    assert!(page.contains("mailto:") && page.contains("reply by mail"), "{page}");
    let findable = built.built().artifacts.findable.as_ref().unwrap();
    assert_eq!(hits(findable, "openword"), ["/a/"]);
    for typed in ["wren", "post", "example", "wren@post.example", "mailto", "reply", "mail"] {
        assert_eq!(hits(findable, typed), [""; 0], "{typed}");
    }
}

#[test]
fn the_words_of_the_home_page_and_of_a_section_are_found_with_its_name_and_address() {
    let case = Case::new("search of the pages that list others").file("_ink.toml", "title = \"wren\"\n");
    let case = case.file("_readme.md", "I mend tandems.\n").file("2026-01-01-a.md", "# A\n");
    let case = case.file("notes/_readme.md", "# Shop notes\n\nWhat the *vise* holds.\n").file("notes/b.md", "# B\n");
    let case = case.file("rides.md", "# Rides\n\nAll by night.\n").file("rides/2026-01-02-c.md", "# C\n");
    let built = case.file("bare/2026-01-03-d.md", "# D\n").build();
    let findable = built.built().artifacts.findable.as_ref().unwrap();
    for (typed, title, address) in [
        ("tandems", "wren", "/#:~:text=I%20mend%20tandems%2E"),
        ("vise", "Shop notes", "/notes/#:~:text=What%20the%20vise%20holds%2E"),
        ("shop", "Shop notes", "/notes/"),
        ("night", "Rides", "/rides/#:~:text=All%20by%20night%2E"),
        ("bare", "bare", "/bare/"),
    ] {
        let Ok(page) = Search::of(&findable.masthead).answer(&Query::of(typed), findable, |_| true);
        let html = scraper::Html::parse_document(&page);
        let links: Vec<(String, &str)> = html
            .select(&scraper::Selector::parse("main ul a").unwrap())
            .map(|link| (link.text().collect(), link.attr("href").unwrap()))
            .collect();
        assert_eq!(links, [(title.to_owned(), address)], "{typed}");
    }
    assert_eq!(hits(findable, "wren"), ["/"]);
}

#[test]
fn a_result_leads_to_words_that_stand_in_one_block_of_the_page() {
    let text = "# Oil, and more\n\nThe bracket[^1] was stuck, and no *very* thick **oil-can** would do, not \"R&D\" `grease`.\n\n\
        A formula $x$ and an end\n\n- first thing\n- second   thing\n\n| head | cell one |\n|---|---|\n| a | cell two |\n\n\
        ```rust\nlet alpha  =  beta;\n    gamma();\n```\n\n> quoted words\n> go on\n\nterm\n: what it means\n\n\
        ![a tandem](https://x.test/t.png)\n\nline one\\\nline two\n\n[^1]: Under the note.\n";
    let built = Case::new("search leads to the words").file("a.md", text).build();
    let findable = built.built().artifacts.findable.as_ref().unwrap();
    let page = String::from_utf8(built.served("/a/").bytes.to_vec()).unwrap();
    let html = scraper::Html::parse_document(&page);
    let blocks: Vec<String> = View::elements(&html)
        .filter(|e| ["p", "li", "td", "th", "pre", "dt", "dd", "figcaption"].contains(&e.value().name()))
        .map(|e| (e.value().name() == "pre", e.text().collect::<String>()))
        // As a browser shows it: spaces in a row are one, but not in code.
        .map(|(code, text)| if code { text } else { text.split_whitespace().collect::<Vec<_>>().join(" ") })
        .collect();
    let draw = |typed: &str| {
        let Ok(page) = Search::of(&findable.masthead).answer(&Query::of(typed), findable, |_| true);
        let html = scraper::Html::parse_document(&page);
        let link = html.select(&scraper::Selector::parse("main ul a").unwrap()).next().unwrap();
        link.value().attr("href").unwrap().to_owned()
    };
    for typed in [
        "bracket", "stuck", "very", "oil can", "thick", "R&D", "grease", "formula", "end", "second", "cell two",
        "alpha", "gamma", "quoted", "term", "means", "line", "note",
    ] {
        let link = draw(typed);
        let (route, words) = link.split_once("#:~:text=").unwrap_or_else(|| panic!("{typed} leads to {link}"));
        assert_eq!(route, "/a/");
        assert!(words.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'%'), "{words}");
        let words = percent_decode_str(words).decode_utf8().unwrap();
        assert!(
            !words.is_empty() && blocks.iter().any(|block| block.contains(&*words)),
            "{typed}: {words} in {blocks:#?}"
        );
    }
    assert_eq!(draw("tandem"), "/a/", "a picture's words are not on the page");
    assert_eq!(draw("more"), "/a/", "nor is a title in its text");
}

#[test]
fn words_past_the_limit_are_left_and_the_newest_stay() {
    let case = || {
        let case = Case::new("search past the limit").file("2026-01-01-old.md", "# Old\n\noldword\n");
        case.file("2026-01-02-new.md", "# New\n\nnewword\n")
    };
    let whole = case().build();
    let pages = whole.built().artifacts.findable.as_ref().unwrap().pages.values();
    let bytes: usize = pages.map(|page| page.head.plain().len() + page.body.as_ref().unwrap().plain().len()).sum();
    let built = case().host(move |plan| plan.set("search_bytes", &(bytes - 1).to_string())).build();
    let findable = built.built().artifacts.findable.as_ref().unwrap();
    assert_eq!(
        (hits(findable, "newword").len(), hits(findable, "oldword").len(), hits(findable, "old").len()),
        (1, 0, 1)
    );
}

#[test]
fn the_page_leads_to_nothing_a_writer_styled_and_a_site_may_be_without() {
    let case = Case::new("search without the writer's style").file("a.md", "# A\n");
    let built = case.file("_styles.css", "p { color: red }").file("_footer.md", "[me](https://me.test/)\n").build();
    let findable = built.built().artifacts.findable.as_ref().unwrap();
    let Ok(page) = Search::of(&findable.masthead).answer(&Query::of("a"), findable, |_| true);
    assert!(!page.contains("/style.css") && !page.contains("me.test") && page.contains("noindex"), "{page}");
    let mut linked = page.split("href=\"").skip(1).filter_map(|rest| rest.split('"').next());
    assert!(
        linked.all(|href| !href.starts_with("/ink/") || built.artifact(href).is_some()),
        "a sheet that is not there"
    );
    let none = |built: &ink_harness::Outcome<_>| built.built().artifacts.findable.is_none();
    let off = built.then().file("_ink.toml", "search = false\n").build();
    assert!(none(&off));
    let theirs = off.then().remove("_ink.toml").file("search.md", "# Mine\n").build();
    assert!(none(&theirs));
}
