use model::{Block, Dropped, Inline, Mark, Problem};

use super::{MARKDOWN, read};

#[test]
fn html_that_says_nothing_or_ends_a_line_is_no_loss() {
    let read = |text| read(MARKDOWN, text, 1);
    for text in ["a <!-- b --> c", "<!-- more -->\n\n<!--\nx <p>y</p>\n-->\n", "</div>\n", "<br>\n<br/>\n\nx"] {
        assert_eq!(read(text).notes, [], "{text}");
    }
    assert_eq!(read("</div><p>lost</p>\n").notes.len(), 1);
    assert_eq!(read("<?php echo 1; ?>\n").notes[0].problem.to_string(), "html left out: <?php>");
    for text in ["<!-- more --> on it goes\n", "</div> on it goes\n"] {
        let notes = read(text).notes;
        assert!(notes[0].problem.to_string().starts_with("words left out:") && notes.len() == 1, "{notes:?}");
    }
    let words = |text: &str| Inline::Text(text.to_owned());
    assert_eq!(read("a<br>b").doc.blocks, [Block::Paragraph(vec![words("a"), Inline::Break, words("b")])]);
    let Block::Table { rows, .. } = &read("| a |\n|---|\n| b<BR />c |\n").doc.blocks[0] else { panic!() };
    assert_eq!(rows[0][0], [words("b"), Inline::Break, words("c")]);
}

#[test]
fn a_tag_that_only_marks_words_is_that_mark() {
    let read = |text| read(MARKDOWN, text, 1);
    let words = |text: &str| Inline::Text(text.to_owned());
    let marked = |mark, inner| Inline::Marked(mark, inner);
    let line = |text| match &*read(text).doc.blocks {
        [Block::Paragraph(line)] if read(text).notes.is_empty() => line.clone(),
        other => panic!("{text}: {other:?}"),
    };
    let small = |mark, text| [words("H"), marked(mark, vec![words(text)]), words("O")];
    assert_eq!(line("H<sub>2</sub>O"), small(Mark::Subscript, "2"));
    assert_eq!(line("H<SUP >th</sup>O"), small(Mark::Superscript, "th"));
    assert_eq!(line("H<b>(a)</b>O"), small(Mark::Strong, "(a)"));
    let deep = vec![words("a "), marked(Mark::Emphasis, vec![words("b")]), marked(Mark::Strong, vec![words("c")])];
    assert_eq!(line("<b>a *b*<strong>c</strong></b>"), [marked(Mark::Strong, deep)]);
    for (text, tag) in [
        ("a <b>never", "b"),
        ("*a <b>b* c</b>", "b"),
        ("<b>a <i>b</b> c", "i"),
        ("<b class=\"x\">a</b>", "b"),
        ("- <b>a\n\nb</b>", "b"),
    ] {
        let notes = read(text).notes;
        let lost = Problem::MarkdownHtml(Dropped { tag: Some(tag.to_owned()), more: 0 });
        assert_eq!(notes.iter().map(|note| &note.problem).collect::<Vec<_>>(), [&lost], "{text}");
    }
    let nested = "<b>".repeat(100) + "a" + &"</b>".repeat(100);
    assert_eq!(read(&nested).notes.len(), 1, "what is nested too deep is flattened, with a note");
}
