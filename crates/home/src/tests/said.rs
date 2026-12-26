//! What the pages say and fetch.

use scraper::ElementRef;

use super::*;

#[test]
fn only_the_first_window_and_the_walk_are_fetched_before_their_part_is_seen() {
    let front = page(&built(), &Route::home());
    let frames = Selector::parse("iframe").expect("a valid selector");
    let waits = |frame: ElementRef| {
        frame.ancestors().filter_map(ElementRef::wrap).any(|above| above.value().name() == "template")
    };
    let (late, now): (Vec<_>, Vec<_>) = front.select(&frames).partition(|frame| waits(*frame));

    assert_eq!(late.len(), Look::VARIANTS.len());
    assert_eq!(now.len(), 2);
    // What is in `noscript` is text to who runs scripts, as this reader does.
    let spare = Selector::parse("[inert] > noscript").expect("a valid selector");
    let spare = front.select(&spare).filter(|spare| spare.text().any(|text| text.contains("<iframe srcdoc=")));
    assert_eq!(spare.count(), Look::VARIANTS.len(), "and all of them are there without a script");
}

#[test]
fn a_contact_with_signs_of_markdown_in_it_is_still_one_link() {
    let contact = "mailto:a_b*c*_d_@example.org?subject=*hi*%20(you)";
    let site = Home::build(&Here { contact: contact.parse().ok(), ..here() }).unwrap().artifacts;
    for name in ["start/join", "help/key", "help/report"] {
        let page = page(&site, &format!("/docs/{name}/").parse().unwrap());
        assert_eq!(each(&page, "article a[href^=mailto]", "href"), [contact], "{name}");
        let words = Selector::parse("article a[href^=mailto]").unwrap();
        let words: String = page.select(&words).flat_map(|link| link.text()).collect();
        assert_eq!(words, "write to a_b*c*_d_@example.org", "{name}");
    }
}

#[test]
fn the_first_post_of_the_docs_is_sent_as_the_file_it_was_saved_as() {
    let page = page(&built(), &Docs::first());
    let texts = |css: &str| -> Vec<String> {
        let css = Selector::parse(css).unwrap();
        page.select(&css).map(|element| element.text().collect::<String>().trim().to_owned()).collect()
    };
    let blocks = texts("article pre");
    let [make, post, command] = blocks.as_slice() else { panic!("a folder, a post and a command, not {blocks:?}") };
    let folder = make.strip_prefix("mkdir ").unwrap();
    let sent = command.split_whitespace().find(|word| word.contains(".md")).unwrap();
    let saved = sent.strip_prefix(&format!("{folder}/")).unwrap();
    let typed = texts("article li code");
    assert!(!typed.is_empty(), "nothing says how to open a file");
    for opened in typed {
        let path = opened.split_whitespace().last().unwrap().replace('\\', "/");
        assert_eq!(path, sent, "{opened}");
    }

    // And a folder with that file in it has the page the last step opens.
    let mut scan = Scan::new(Limits::NONE);
    scan.file(saved, post.clone().into_bytes()).unwrap();
    let host = Home::host("https://wren.uses.ink".parse().unwrap(), "wren");
    let site = Build::new(host).emit((site::Pages,)).run(&scan.finish(), &mut Cache::default()).unwrap().artifacts;
    let opened = texts("article p code").into_iter().find(|text| text.starts_with('/')).unwrap();
    assert!(site.get(&opened.parse().unwrap()).is_some(), "{opened} is not there");
}

#[test]
fn a_server_with_a_contact_says_where_to_write_and_one_without_says_nothing_of_it() {
    let contact = "mailto:hi@ink.test".parse().ok();
    let site = Home::build(&Here { contact, ..here() }).unwrap().artifacts;
    let routes = [Route::home(), Missing::route(), Home::nobody()];
    let docs = ["start/join", "help/key"].map(|name| format!("/docs/{name}/").parse().unwrap());
    let without = built();
    for route in routes.iter().chain(&docs) {
        let link = "a[href='mailto:hi@ink.test']";
        assert!(!each(&page(&site, route), link, "href").is_empty(), "{route}");
        assert!(each(&page(&without, route), "a[href^=mailto]", "href").is_empty(), "{route}");
    }
    let report = "/docs/help/report/".parse().unwrap();
    assert!(site.get(&report).is_some() && without.get(&report).is_none(), "how to report a site");
}

#[test]
fn the_answer_the_docs_show_is_what_ink_says() {
    let mut cache = Cache::default();
    let gerald = "2026-11-30-gerald.md";
    let gears = "2026-12-18-gear-ratios.md";
    let draft = |files: &mut Files| files.push(("ideas.md".into(), "---\ndraft: true\n---\n\n# ideas".into()));
    send(&mut cache, |files| files.retain(|(name, _)| name != gears)).unwrap();
    let report = send(&mut cache, |files| {
        draft(files);
        files.iter_mut().find(|(name, _)| name == gerald).unwrap().1.push_str("\nx\n");
    })
    .unwrap();
    let said = Listing { report: &report, site: None, rows: show::Shown::Glance, text: |_: &_| None };
    let said = said.draw(&Screen::plain());
    let rows: String = said.split_inclusive('\n').take_while(|line| *line != "\n").collect();
    let docs = include_str!("../../words/docs/send/answers.md");
    let shown = docs.split_once("```diff\n").and_then(|(_, rest)| rest.split_once("```"));
    assert_eq!(shown.map(|(block, _)| block), Some(rows.as_str()));
}

#[test]
fn the_docs_show_markdown_and_what_ink_makes_of_it() {
    let page = page(&built(), &"/docs/write/markdown/".parse().unwrap());
    let find = |css: &str| page.select(&Selector::parse(css).unwrap()).count();
    let typed = Selector::parse("article > blockquote > pre").unwrap();
    let typed: String = page.select(&typed).flat_map(|block| block.text()).collect();
    let made = "article > blockquote > blockquote";
    for (sign, element) in
        [("## ", "h2"), ("**", "strong"), ("*very*", "em"), ("- ", "ul li"), ("](", "a"), ("![", "img")]
    {
        assert!(typed.contains(sign), "{sign} is typed: {typed}");
        assert!(find(&format!("{made} {element}")) > 0, "{sign} becomes {element}");
    }
}
