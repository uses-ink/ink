mod address;
mod html;
mod kept;
mod math;
mod text;

use model::math::Notation;
use model::{Block, Cite, Code, Dropped, Foreign, Inline, Level, Problem};

use super::{Markdown, Read, Ref, Spot, Title, Written};

const MARKDOWN: Markdown = Markdown { depth: 32, code: 1 << 14, math: 1 << 14, notation: Notation::Latex };

fn read(markdown: Markdown, text: &str, first: usize) -> Read {
    let (address, path) = ("https://wren.uses.ink".parse().unwrap(), "notes/a.md".parse().unwrap());
    markdown.read(Written { address: &address, path: &path }, text, first, Title::Opening, &store::Shelf::default())
}

#[test]
fn a_line_ends_in_a_space_only_where_words_have_one() {
    let of = |text: &str| read(MARKDOWN, text, 1).doc.blocks;
    let words = |text: &str| Inline::Text(text.to_owned());
    assert_eq!(
        of("齿轮\n转动，\nand 山\nかわ\n기어\n바퀴\n"),
        [Block::Paragraph(vec![words("齿轮转动， and 山かわ 기어 바퀴")])]
    );
    let Block::Quote { blocks, .. } = &of("> 齿轮\n> 转动\n")[0] else { panic!() };
    assert_eq!(*blocks, [Block::Paragraph(vec![words("齿轮转动")])]);
}

#[test]
fn a_first_level_heading_becomes_the_title_and_leaves_the_body() {
    let read = read(MARKDOWN, "# gear ratios\n\ncounting teeth.\n", 1);
    assert_eq!(read.title.as_deref(), Some("gear ratios"));
    assert_eq!(read.doc.blocks, [Block::Paragraph(vec![Inline::Text("counting teeth.".to_owned())])]);
}

#[test]
fn raw_html_never_reaches_the_document_and_is_noted_by_line() {
    let read = read(MARKDOWN, "hi\n\n<script>alert(1)</script>\n\ntext <u>bold</u> <U>x</U>\n", 4);
    let html = |tag: &str, more| Problem::MarkdownHtml(Dropped { tag: Some(tag.to_owned()), more });
    let lines: Vec<_> = read.notes.iter().map(|n| (n.problem.clone(), n.line)).collect();
    assert_eq!(lines, [(html("script", 0), Some(6)), (html("u", 1), Some(8))]);
    let text = format!("{:?}", read.doc);
    assert!(!text.contains("script"));
    assert!(!text.contains("<u>"));
}

#[test]
fn footnotes_are_numbered_in_reading_order() {
    let read = read(MARKDOWN, "a[^goat] b[^gear]\n\n[^gear]: teeth\n[^goat]: fine\n", 1);
    assert_eq!(read.doc.notes.iter().map(|n| n.label.as_str()).collect::<Vec<_>>(), ["goat", "gear"]);
    let Block::Paragraph(inlines) = &read.doc.blocks[0] else { panic!() };
    assert!(
        inlines.contains(&Inline::Note(Cite { number: 1, nth: 1 }))
            && inlines.contains(&Inline::Note(Cite { number: 2, nth: 1 }))
    );
}

#[test]
fn repeated_headings_get_unique_anchors() {
    let read = read(MARKDOWN, "## Notes\n\n## Notes\n", 1);
    let anchors: Vec<_> = read
        .doc
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Heading { anchor, level: Level::Two, .. } => Some(anchor.as_str().to_owned()),
            _ => None,
        })
        .collect();
    assert_eq!(anchors, ["notes", "notes-2"]);
}

#[test]
fn tight_list_items_and_tasks_hold_their_text() {
    let read = read(MARKDOWN, "- [x] fixed\n- [ ] bread\n", 1);
    let Block::List { items, .. } = &read.doc.blocks[0] else { panic!() };
    assert_eq!(items[0].task, Some(true));
    assert_eq!(items[1].blocks, [Block::Plain(vec![Inline::Text("bread".to_owned())])]);
}

#[test]
fn tables_keep_header_rows_and_alignment() {
    let read = read(MARKDOWN, "| bike | ratio |\n|:--|--:|\n| roadster | 2.11 |\n", 1);
    let Block::Table { align, head, rows } = &read.doc.blocks[0] else { panic!() };
    assert_eq!(head.len(), 2);
    assert_eq!(rows.len(), 1);
    assert_eq!(align, &[model::Align::Left, model::Align::Right]);
}

proptest::proptest! {
    #[test]
    fn any_text_reads_without_panicking(text in "\\PC{0,400}") {
        let _ = read(MARKDOWN, &text, 1);
    }
}

#[test]
fn notes_point_at_the_bytes_they_are_about() {
    let read = read(MARKDOWN, "intro\n\nsee [x](javascript:y) now\n", 3);
    let note = &read.notes[0];
    assert_eq!(note.line, Some(5));
    assert_eq!(note.columns, Some(4..21));
}

#[test]
fn a_bracket_left_open_on_the_line_above_is_no_citation() {
    let read = read(MARKDOWN, ") [^n\n][^n]", 1);
    let places: Vec<_> = read.notes.iter().map(|note| (note.line, note.columns.clone())).collect();
    assert_eq!(places, [(Some(2), Some(1..5))]);
}

#[test]
fn inline_nesting_past_the_depth_is_flattened_whatever_builds_it() {
    let marks = "*".repeat(100_000);
    let brackets = format!("{}a{}", "[".repeat(50_000), "](/x)".repeat(50_000));
    let mixed = format!("{}a{}", "*_".repeat(50_000), "_*".repeat(50_000));
    for text in [format!("{marks}a{marks}"), brackets, mixed] {
        let _ = read(MARKDOWN, &text, 1);
    }
    let read = read(Markdown { depth: 2, ..MARKDOWN }, "***~~a~~*** b", 1);
    assert_eq!(read.notes.iter().map(model::Diagnostic::code).collect::<Vec<_>>(), [Code::MarkdownDeep]);
    assert_eq!(read.doc.words(), 2);
}

#[test]
fn many_equal_headings_and_footnotes_read_in_linear_time() {
    let headings = "# a\n".repeat(50_000);
    let last = read(MARKDOWN, &headings, 1).doc.anchors().last().map(ToString::to_string);
    assert_eq!(last.as_deref(), Some("a-49999"));
    let cited: String = (0..20_000).map(|n| format!("x[^{n}]\n\n[^{n}]: y\n\n")).collect::<Vec<_>>().concat();
    assert_eq!(read(MARKDOWN, &cited, 1).doc.notes.len(), 20_000);
    for open in ["[[", "{{", "](a. "] {
        assert_eq!(noted(&open.repeat(100_000)), [], "{open}");
    }
    assert_eq!(noted(&["](".repeat(100_000), ")".to_owned()].concat()), []);
}

fn noted(text: &str) -> Vec<(Problem, Option<usize>)> {
    read(MARKDOWN, text, 1).notes.into_iter().map(|note| (note.problem, note.line)).collect()
}

#[test]
fn an_option_keeps_its_dashes_and_a_pause_gets_its_dash() {
    let said = |text| read(MARKDOWN, text, 1).doc.blocks;
    let text = |words: &str| [Block::Paragraph(vec![Inline::Text(words.to_owned())])];
    assert_eq!(said("run it with --last, or (--sync)."), text("run it with --last, or (--sync)."));
    assert_eq!(said("a pause -- so -- and 1--2"), text("a pause \u{2013} so \u{2013} and 1\u{2013}2"));
}

#[test]
fn marks_of_other_programs_are_noted_once() {
    let foreign = Problem::MarkdownForeign;
    assert_eq!(noted("see [[gears]] and [[more]]"), [(foreign(Foreign::Wikilink), Some(1))]);
    assert_eq!(noted("a\n\nb %%secret *one* %%"), [(foreign(Foreign::Comment), Some(3))]);
    assert_eq!(noted("100%% sure"), []);
    assert_eq!(noted("{{< figure src=\"a.png\" >}}"), [(foreign(Foreign::Template), Some(1))]);
    for lone in ["so $x{$ is", "$\\frac{x}{y}}$", "$cases(delim: \"{\", x, y)$", "$}x{$"] {
        assert_eq!(noted(lone), [(foreign(Foreign::Braces), Some(1))], "{lone}");
    }
    let spaced = Problem::MarkdownSpaced("![a](<my file.png>)".to_owned());
    assert_eq!(noted("see ![a](my file.png)"), [(spaced, Some(1))]);
    for fine in ["`[[x]]`", "    %% x", "```\n{{ x }}\n```", "\\[[x]]", "[a](<my file.md>)", "a [b](so they say) c"] {
        assert_eq!(noted(fine).iter().filter(|(p, _)| matches!(p, Problem::MarkdownForeign(_))).count(), 0, "{fine}");
    }
}

#[test]
fn a_fence_that_is_never_closed_is_noted() {
    assert_eq!(noted("a\n\n```\nb\n\nc\n"), [(Problem::MarkdownOpen, Some(3))]);
    assert_eq!(noted("````\nb\n```\n"), [(Problem::MarkdownOpen, Some(1))]);
    for closed in ["```\nb\n```\n", "~~~~\nb\n~~~~~", "> ```\n> b\n> ```\n", "```\n```", "> ```\n> b\n\nmore"] {
        assert_eq!(noted(closed), [], "{closed}");
    }
}

#[test]
fn an_empty_heading_is_no_title() {
    assert_eq!(read(MARKDOWN, "#\n\nwords", 1).title, None);
}

/// How long a page takes to read, and whether it opens with its contents, go by this.
#[test]
fn words_are_counted_where_a_script_has_no_spaces() {
    let count = |text| read(MARKDOWN, text, 1).doc.words();
    assert_eq!(count("the duck was very surprised."), 5);
    assert!(count("私たちは嵐山から歩き始めました。そして、とても長い一日になりました。") >= 10);
    assert!(count("วันนี้อากาศดีมาก") >= 3);
}
