//! ink says what markdown says: every example of the `CommonMark` specification has the same elements and the same
//! text on an ink page as in the HTML pulldown-cmark writes, raw HTML apart, which ink drops.

#![cfg(test)]

use std::fmt::Write as _;

use ink_harness::Case;
use pulldown_cmark::{Event, Parser};
use scraper::{ElementRef, Html, Node, Selector};

#[derive(serde::Deserialize)]
struct Example {
    #[serde(rename = "example")]
    number: usize,
    section: String,
    markdown: String,
}

/// The examples ink takes another way. 168 has a tag that marks words, which ink reads as that mark. 603 has a
/// backslash in an address: browsers read it as a slash, and ink leaves an address as it is written. The others say
/// that an address without brackets is text; ink links it, as GitHub does.
const APART: [usize; 7] = [168, 602, 603, 606, 608, 611, 612];

/// Elements whose edges make space around them mean nothing.
const BLOCKS: [&str; 16] =
    ["p", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "ul", "ol", "li", "pre", "hr", "table", "br", "section"];

/// The elements and the text inside `element`, written the same way for both: links and pictures by their text,
/// since ink leaves out those that lead nowhere, and a first-level heading as the second level ink gives it.
fn said(element: ElementRef<'_>, out: &mut String) {
    for child in element.children() {
        match child.value() {
            Node::Text(text) => out.push_str(text),
            Node::Element(inner) => {
                let Some(inside) = ElementRef::wrap(child) else { continue };
                // Where it leads on the web; ink leaves out what leads nowhere, and pictures over plain http.
                for (name, schemes) in [("href", &["http", "https", "mailto"][..]), ("src", &["https"])] {
                    let url = inner.attr(name).and_then(|url| url::Url::parse(url).ok());
                    if let Some(url) = url.filter(|url| schemes.contains(&url.scheme())) {
                        let _ =
                            write!(out, "({})", percent_encoding::percent_decode_str(url.as_str()).decode_utf8_lossy());
                    }
                }
                match inner.name() {
                    // A link may lead nowhere here, and a span is a colour.
                    "a" | "span" => said(inside, out),
                    "img" => out.push_str(inner.attr("alt").unwrap_or_default()),
                    name => {
                        let name = if name == "h1" { "h2" } else { name };
                        let start = inner.attr("start").map(|start| format!(" start={start}")).unwrap_or_default();
                        let _ = write!(out, "<{name}{start}>");
                        said(inside, out);
                        let _ = write!(out, "</{name}>");
                    }
                }
            }
            _ => {}
        }
    }
}

/// The same with every run of space as one, and none at the edges of blocks.
fn squeezed(element: ElementRef<'_>) -> String {
    let mut text = String::new();
    said(element, &mut text);
    let mut text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for name in BLOCKS {
        for tag in [format!("<{name}>"), format!("</{name}>")] {
            text = text.replace(&format!(" {tag}"), &tag).replace(&format!("{tag} "), &tag);
        }
    }
    text.trim().to_owned()
}

#[test]
fn every_example_of_the_specification_is_said_whole() {
    let spec = std::fs::read_to_string("fixtures/commonmark/spec.json").unwrap();
    let examples: Vec<Example> = serde_json::from_str(&spec).unwrap();
    assert_eq!(examples.len(), 652);
    let folder = examples.iter().fold(Case::new("commonmark"), |case, Example { number, markdown, .. }| {
        case.file(&format!("x/e{number}.md"), &format!("# Example\n\n{markdown}"))
    });
    let site = folder.build();
    let text = Selector::parse(".e-content").unwrap();
    let mut wrong = Vec::new();
    for Example { number, section, markdown } in examples.iter().filter(|example| !APART.contains(&example.number)) {
        let page = Html::parse_document(std::str::from_utf8(&site.served(&format!("/x/e{number}/")).bytes).unwrap());
        let ours = squeezed(page.select(&text).next().unwrap());
        let events = Parser::new_ext(markdown, site::Markdown::options());
        let events = events.filter(|event| !matches!(event, Event::Html(_) | Event::InlineHtml(_)));
        let mut html = String::new();
        pulldown_cmark::html::push_html(&mut html, events);
        let theirs = squeezed(Html::parse_fragment(&html).root_element());
        if ours != theirs {
            wrong.push(format!("{number} ({section})\n  markdown {markdown:?}\n  wanted {theirs}\n  found  {ours}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), examples.len(), wrong.join("\n"));
}
