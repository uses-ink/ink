use super::*;

#[test]
fn a_javascript_link_is_refused_and_kept_as_text() {
    let read = read(MARKDOWN, "[click](javascript:alert(1))\n", 1);
    assert_eq!(read.notes[0].code(), Code::LinkRefused);
    let Block::Paragraph(inlines) = &read.doc.blocks[0] else { panic!() };
    assert!(matches!(&inlines[0], Inline::Link { target: Ref::Gone, .. }));
}

#[test]
fn only_schemes_a_page_may_use_are_links() {
    let (address, path) = ("https://wren.uses.ink".parse().unwrap(), "notes/a.md".parse().unwrap());
    let of = |written: &str| {
        let (link, note) = Written { address: &address, path: &path }.read(written, Spot { line: 1, start: 0, end: 0 });
        (link, note.map(|note| note.code()))
    };
    assert!(matches!(of("https://example.com"), (Ref::Web(_), None)));
    assert!(matches!(of("mailto:me@x.test"), (Ref::Web(_), None)));
    assert!(matches!(of("b.md"), (Ref::Local { .. }, None)));
    assert_eq!(of(" "), (Ref::Gone, Some(Code::LinkEmpty)));
    for refused in ["data:text/html,x", " JavaScript:alert(1)", "java\nscript:alert(1)", "https://"] {
        assert_eq!(of(refused), (Ref::Gone, Some(Code::LinkRefused)), "{refused}");
    }
}

#[test]
fn a_picture_written_out_in_a_link_does_not_fill_the_note() {
    let read = read(MARKDOWN, &format!("[x](data:image/png;base64,{})\n", "a".repeat(9000)), 1);
    let said = read.notes[0].problem.to_string();
    assert!(
        said.starts_with("link data:image/png") && said.ends_with("a… refused, kept as text") && said.len() < 200,
        "{said}"
    );
}

#[test]
fn an_address_that_marks_cut_in_two_is_no_link() {
    let links = |text: &str| {
        let blocks = read(MARKDOWN, text, 1).doc.blocks;
        let [Block::Paragraph(inlines)] = blocks.as_slice() else { panic!("{blocks:?}") };
        inlines.iter().filter(|inline| matches!(inline, Inline::Link { .. })).count()
    };
    assert_eq!(links("see https://example.com/a*b*c"), 0);
    assert_eq!(links("see https://example.com/a\\_b"), 1, "an escape cuts nothing");
    assert_eq!(links("see https://example.com/a *b* and https://example.com/b"), 2);
}

#[test]
fn the_punctuation_around_an_address_is_no_part_of_it() {
    let led = |text: &str| {
        let blocks = read(MARKDOWN, text, 1).doc.blocks;
        let [Block::Paragraph(inlines)] = blocks.as_slice() else { panic!("{blocks:?}") };
        let url = |inline: &Inline<Ref>| match inline {
            Inline::Link { target: Ref::Web(url), .. } => Some(url.as_str().to_owned()),
            _ => None,
        };
        inlines.iter().filter_map(url).collect::<Vec<_>>()
    };
    for text in ["\"https://a.test/x\"", "'https://a.test/x'", "https://a.test/x...", "https://a.test/x.\"---"] {
        assert_eq!(led(text), ["https://a.test/x"], "{text}");
    }
    assert_eq!(led("\"www.a.test\""), ["https://www.a.test"]);
    assert_eq!(led("https://a.test/a--b'c"), ["https://a.test/a--b'c"], "inside it they stay as typed");
    assert_eq!(led("\"https://\" and https://a.test:99999999"), Vec::<String>::new(), "nothing can follow these");
}

#[test]
fn text_full_of_what_may_be_addresses_reads_in_linear_time() {
    for part in ["www.", "http://", "https://a.b", "a@", "@a.b", "a.", "://", "a-", "--", "www.a.b--", "(www.a.b"] {
        assert!(!read(MARKDOWN, &part.repeat(100_000), 1).doc.blocks.is_empty(), "{part}");
    }
}
