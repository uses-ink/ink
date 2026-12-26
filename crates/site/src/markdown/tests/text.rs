use super::{MARKDOWN, read};

#[test]
fn a_line_break_between_wide_characters_is_no_space() {
    let shown = |text| {
        let doc = read(MARKDOWN, text, 1).doc;
        doc.all().flat_map(model::Block::lines).map(model::Inline::plain).collect::<String>()
    };
    assert_eq!(shown("始めました。\n次の行は"), "始めました。次の行は");
    assert_eq!(shown("> **重要。**\n> 次"), "重要。次");
    assert_eq!(shown("one\ntwo"), "one two");
    assert_eq!(shown("京都\nkyoto"), "京都 kyoto");
    assert_eq!(shown("한국어\n한국어"), "한국어 한국어");
    assert_eq!(shown("yes 🎉\n🎉 no"), "yes 🎉 🎉 no");
}

#[test]
fn a_br_breaks_the_line_and_is_no_html_to_speak_of() {
    let read = read(MARKDOWN, "| a |\n|---|\n| one<br>two<BR />three |\n", 1);
    assert_eq!(read.notes, []);
    let lines: Vec<_> = read.doc.all().flat_map(model::Block::lines).collect();
    assert_eq!(lines.iter().flat_map(|line| line.iter()).filter(|i| matches!(i, model::Inline::Break)).count(), 2);
}

#[test]
fn stars_that_make_nothing_bold_are_noted() {
    let noted = |text| read(MARKDOWN, text, 1).notes.iter().map(model::Diagnostic::code).collect::<Vec<_>>();
    assert_eq!(noted("これは**「かぎ括弧」**です"), [model::Code::MarkdownForeign]);
    for fine in ["**bold** and **「括弧」** alone", "2 ** 3 ** 4", "\\*\\*not\\*\\* bold", "`a**「b」**c`"] {
        assert_eq!(noted(fine), [], "{fine}");
    }
}

#[test]
fn what_other_programs_write_above_a_heading_or_a_quote_is_noted() {
    let noted = |text| read(MARKDOWN, text, 1).notes.iter().map(model::Diagnostic::code).collect::<Vec<_>>();
    for brought in [
        "## Gears {#teeth}",
        "# Gears {#teeth}",
        "> > [!note] a title",
        "> [!note] a title\n> x",
        "> [!info]-\n> x",
        "> [!info]+ a title",
        "> [!two words]\n> x",
        "- > [!todo]",
    ] {
        assert_eq!(noted(brought), [model::Code::MarkdownForeign], "{brought}");
    }
    for fine in [
        "## the set {a, b}",
        "> [!NOTE]\n> x",
        "> a [!] sign",
        "> \\[!note] a title",
        "> [!note](https://example.org) is a link",
        "> [!note][there]\n\n[there]: https://example.org",
        "`{#if}` in prose {#x}",
        "## Use `{#x}`",
        "> > [!NOTE]\n> > x",
    ] {
        assert_eq!(noted(fine), [], "{fine}");
    }
}
