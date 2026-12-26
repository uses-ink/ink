use model::{Artifacts, Fate, Kind, Media, Report, Route};

mod linked;
mod shut;

use super::{Folder, Law, Laws, Linked, View};

const HEAD: &str = r#"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="x"><title>t</title><link rel="canonical" href="https://x.test/"></head><body>"#;

fn site(body: &str) -> Artifacts {
    let mut artifacts = Artifacts::within(1 << 20);
    artifacts.put(Route::home(), Media::Html, format!("{HEAD}{body}</body></html>").into_bytes()).unwrap();
    artifacts
}

fn laws(artifacts: &Artifacts) -> Vec<&'static str> {
    Laws::default().breaches(&View::new(artifacts, &Report::default())).iter().map(|b| b.law).collect()
}

#[test]
fn a_sound_page_breaks_nothing() {
    assert_eq!(
        laws(&site(r#"<h2 id="a">a</h2><a href="/#a">x</a><a href="https://web.test/">w</a>"#)),
        Vec::<&str>::new()
    );
}

#[test]
fn a_link_to_a_missing_file_breaks_links() {
    assert_eq!(laws(&site(r#"<a href="/gone/">x</a>"#)), ["links"]);
    assert_eq!(laws(&site(r#"<a href="gone.md">x</a>"#)), ["links"], "a page has no neighbours to name");
    assert_eq!(laws(&site(r#"<img src="/a.png" alt="" srcset="/a-8w.avif 8w">"#)), ["links", "links"]);
}

#[test]
fn an_address_of_the_site_itself_is_a_link_to_it() {
    assert_eq!(laws(&site(r#"<a href="https://x.test/gone/#a">x</a><a href="https://y.test/gone/">y</a>"#)), ["links"]);
    let listing = |media, name: &str, text: &str| {
        let mut artifacts = site("");
        artifacts.put(name.parse().unwrap(), media, text.as_bytes().to_vec()).unwrap();
        laws(&artifacts)
    };
    let feed = r#"<feed><link href="https://x.test/"/><entry><link href="https://x.test/gone/"/></entry></feed>"#;
    assert_eq!(listing(Media::Atom, "/feed.xml", feed), ["links"]);
    let map = "<urlset><url><loc>https://x.test/</loc></url><url><loc>https://x.test/gone/</loc></url></urlset>";
    assert_eq!(listing(Media::Xml, "/sitemap.xml", map), ["links"]);
    let bent = "<urlset><x></y><url><loc>https://x.test/gone/</loc></url></urlset>";
    assert_eq!(listing(Media::Xml, "/sitemap.xml", bent), ["links"], "what cannot be read is not passed over");
}

#[test]
fn a_drawing_that_runs_something_breaks_inert() {
    for (inside, breaches) in
        [("<path/>", 0), ("<script>x</script>", 1), (r#"<a onclick="x"/>"#, 1), ("<foreignObject/>", 1)]
    {
        let mut artifacts = site("");
        let drawing = format!(r#"<svg xmlns="http://www.w3.org/2000/svg">{inside}</svg>"#);
        artifacts.put("/a.svg".parse().unwrap(), Media::Svg, drawing.into_bytes()).unwrap();
        assert_eq!(laws(&artifacts), vec!["inert"; breaches], "{inside}");
    }
}

#[test]
fn an_anchor_to_no_element_breaks_anchors() {
    assert_eq!(laws(&site(r##"<a href="#nowhere">x</a>"##)), ["anchors"]);
    assert_eq!(laws(&site(r#"<a href="https://x.test/#nowhere">x</a>"#)), ["anchors"]);
    assert_eq!(laws(&site(r#"<a href="https://web.test/#nowhere">x</a>"#)), Vec::<&str>::new());
}

#[test]
fn script_handlers_and_inline_styles_break_inert() {
    assert_eq!(laws(&site("<script>x</script>")), ["inert"]);
    assert_eq!(laws(&site(r#"<p onclick="x" style="color:red">x</p>"#)), ["inert", "inert"]);
    assert_eq!(laws(&site(r#"<a href="javascript:x">x</a>"#)), ["inert"]);
}

#[test]
fn a_page_without_a_title_breaks_head() {
    let mut artifacts = Artifacts::within(1 << 20);
    artifacts.put(Route::home(), Media::Html, b"<!doctype html><p>x</p>".to_vec()).unwrap();
    assert_eq!(laws(&artifacts), ["head"; 4]);
    let mut artifacts = Artifacts::within(1 << 20);
    artifacts.put(Route::home(), Media::Html, HEAD.replace("https://x.test/", "/").into_bytes()).unwrap();
    assert_eq!(laws(&artifacts), ["head"], "an address without its site");
}

#[test]
fn a_fraction_of_one_part_breaks_formulas() {
    let around = |inside: &str| laws(&site(&format!("<math>{inside}</math>")));
    for two in ["mfrac", "mroot", "msub", "msup", "munder", "mover"] {
        assert_eq!(around(&format!("<{two}><mi>a</mi></{two}>")), ["formulas"], "{two}");
    }
    for three in ["msubsup", "munderover"] {
        assert_eq!(around(&format!("<{three}><mi>a</mi><mi>b</mi></{three}>")), ["formulas"], "{three}");
    }
    assert_eq!(around("<mfrac><mi>a</mi><mrow><mi>b</mi><mi>c</mi></mrow></mfrac>"), Vec::<&str>::new());
}

#[test]
fn an_id_twice_breaks_ids() {
    assert_eq!(laws(&site(r#"<p id="a"></p><p id="a"></p>"#)), ["ids"]);
}

#[test]
fn a_promised_route_the_site_lacks_breaks_ledger() {
    let mut report = Report::default();
    report.add("a.md", Fate::Published(Kind::Page, "/a/".parse::<Route>().unwrap()), Vec::new());
    report.add("a.md", Fate::Hidden, Vec::new());
    let breaches: Vec<_> =
        Laws::default().breaches(&View::new(&Artifacts::within(1 << 20), &report)).iter().map(|b| b.law).collect();
    assert_eq!(breaches, ["ledger", "ledger"]);
}

#[test]
fn the_empty_set_of_laws_checks_nothing() {
    assert_eq!(().breaches(&View::new(&site("<script>x</script>"), &Report::default())), []);
}

#[test]
fn a_bare_hash_is_the_top_of_the_page() {
    assert_eq!(laws(&site(r##"<a href="#">top</a>"##)), Vec::<&str>::new());
}

#[test]
fn a_javascript_url_with_a_tab_or_a_space_still_breaks_inert() {
    assert_eq!(laws(&site(r#"<a href="java&#9;script:x">x</a>"#)), ["inert"]);
    assert_eq!(laws(&site(r#"<a href=" JavaScript:x">x</a>"#)), ["inert"]);
    assert_eq!(laws(&site(r#"<meta http-equiv="refresh" content="0; url=javascript:x">"#)), ["inert"]);
}

#[test]
fn an_id_inside_a_template_is_not_on_the_page() {
    let page = r##"<template><p id="a"></p></template><a href="#a">x</a>"##;
    assert_eq!(laws(&site(page)), ["anchors"]);
    assert_eq!(laws(&site(r#"<template><p id="a"></p></template><p id="a"></p>"#)), Vec::<&str>::new());
}

#[test]
fn urls_are_read_as_a_browser_reads_them() {
    let read = |body: &str| {
        let html = scraper::Html::parse_document(body);
        View::urls(&html).into_iter().map(|(_, url)| url).collect::<Vec<_>>()
    };
    assert_eq!(read(r#"<img srcset="/a,b.avif 16w, /c.avif 2x,/d.avif">"#), ["/a,b.avif", "/c.avif", "/d.avif"]);
    assert_eq!(read(r#"<meta http-equiv="Refresh" content="0; URL='/new/'">"#), ["/new/"]);
    assert_eq!(read(r#"<a href=" /gone/">x</a>"#), ["/gone/"]);
}

#[test]
fn a_font_without_its_licence_breaks_licensed() {
    let with = |names: &[&str]| {
        let mut artifacts = site("");
        for name in names {
            let media = if name.ends_with("woff2") { Media::Woff2 } else { Media::Text };
            artifacts.put(name.parse().unwrap(), media, b"x".to_vec()).unwrap();
        }
        laws(&artifacts)
    };
    assert_eq!(with(&["/ink/quill.0f3a91c2d4e5.woff2"]), ["licensed"]);
    assert_eq!(with(&["/ink/quill.0f3a91c2d4e5.woff2", "/ink/fonts.txt"]), Vec::<&str>::new());
    assert_eq!(with(&["/shoe.woff2"]), Vec::<&str>::new(), "a writer's own font is theirs to answer for");
}

#[test]
fn an_entry_of_a_feed_that_counts_on_its_page_breaks_mailed() {
    let feed = |content: &str| {
        let text = content.replace('<', "&lt;").replace('>', "&gt;");
        let feed = format!(r#"<feed><entry><content type="html">{text}</content></entry></feed>"#);
        let mut artifacts = site("");
        artifacts.put("/feed.xml".parse().unwrap(), Media::Atom, feed.into_bytes()).unwrap();
        laws(&artifacts)
    };
    assert_eq!(feed(r#"<img src="https://web.test/a.png"><a href="https://x.test/">x</a>"#), Vec::<&str>::new());
    for wrong in [
        r#"<img src="/a.png">"#,
        r##"<a href="#a">x</a>"##,
        r#"<img src="https://x.test/gone.jpg">"#,
        "<picture></picture>",
        r#"<img srcset="https://web.test/a.png 1x">"#,
    ] {
        assert_eq!(feed(wrong), ["mailed"], "{wrong}");
    }
}

#[test]
fn a_draft_among_what_is_searched_breaks_searched() {
    let built = |drafts: bool| {
        let case = crate::Case::new("a draft that is searched").file("a.md", "# A\n").file("_b.md", "# B\n");
        let case = case.file("c.md", "---\ndraft: true\n---\n# C\n").host(|plan| plan.set("secret", "7")).build();
        let mut artifacts = case.built().artifacts.clone();
        let draft = artifacts.iter().find(|(route, _)| route.as_str().starts_with("/drafts/")).unwrap().0.clone();
        let findable = artifacts.findable.as_mut().unwrap();
        assert_eq!(findable.pages.keys().map(Route::as_str).collect::<Vec<_>>(), ["/a/"]);
        if drafts {
            findable.pages.extend(findable.pages.values().next().cloned().map(|words| (draft, words)));
        }
        laws(&artifacts)
    };
    assert_eq!((built(false), built(true)), (vec![], vec!["searched"]));
}
