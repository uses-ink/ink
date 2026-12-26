use model::math::Notation;
use model::{Block, Code, Inline};

use super::{MARKDOWN, noted, read};
use crate::markdown::Markdown;

#[test]
fn dollars_around_math_are_a_formula_and_prices_are_not() {
    let formulas = |text: &str| -> Vec<(String, bool)> {
        let doc = read(MARKDOWN, text, 1).doc;
        let lines: Vec<_> = doc.all().flat_map(Block::lines).flat_map(Inline::deep).collect();
        let math = lines.into_iter().filter_map(|inline| match inline {
            Inline::Math(formula) => Some((formula.typed.clone(), formula.display)),
            _ => None,
        });
        math.collect()
    };
    assert_eq!(formulas("so $x^2$ is"), [("x^2".to_owned(), false)]);
    assert_eq!(formulas("$$\n\\frac{a}{b}\n$$"), [("\n\\frac{a}{b}\n".to_owned(), true)]);
    for text in ["$5 and $10", "$5-$10", "$5/$10 each", "a $ b $ c", "\\$x\\$", "`$x$`", "US$5, US$6"] {
        assert_eq!(formulas(text), [], "{text}");
        assert_eq!(noted(text), [], "{text}");
    }
    let prices = read(MARKDOWN, "from $5-$10 now", 1).doc.blocks;
    assert_eq!(prices, [Block::Paragraph(vec![Inline::Text("from $5-$10 now".to_owned())])]);
}

#[test]
fn what_is_in_a_formula_is_no_mark_of_another_program() {
    assert_eq!(noted("$[[x]]$ and ${{x}}$ and $$a %% b\n$$ and $[a](b c.d)$"), []);
}

#[test]
fn a_formula_ink_cannot_draw_is_shown_as_written() {
    let read = read(MARKDOWN, "so $\\nope x$ is\n", 3);
    let Block::Paragraph(inlines) = &read.doc.blocks[0] else { panic!() };
    assert_eq!(inlines[1], Inline::Code("\\nope x".to_owned()));
    assert_eq!((read.notes[0].code(), read.notes[0].line), (Code::MathCommand, Some(3)));
    assert_eq!(read.notes[0].columns, Some(4..9));
}

#[test]
fn formulas_past_the_limits_are_noted_and_shown_as_written() {
    let nested = format!("${}x{}$ ", "{".repeat(2000), "}".repeat(2000));
    let markdown = Markdown { math: 1 << 18, ..MARKDOWN };
    let nested = read(markdown, &nested.repeat(200), 1);
    assert!(nested.notes.iter().all(|note| note.code() == Code::MathBig));
    let read = read(Markdown { math: 100, ..MARKDOWN }, "$a$ $b$ $c$", 1);
    assert_eq!(read.notes.iter().map(model::Diagnostic::code).collect::<Vec<_>>(), [Code::MathBig]);
}

#[test]
fn a_mistake_is_noted_at_its_own_place_on_its_own_line() {
    let place = |text: &str| {
        let note = read(MARKDOWN, text, 1).notes.remove(0);
        (note.line, note.columns)
    };
    assert_eq!(place("so $a + \\nope$"), (Some(1), Some(8..13)));
    assert_eq!(place("$$\na +\n\\nope\n$$"), (Some(3), Some(0..5)));
    assert_eq!(place("$x^$"), (Some(1), Some(3..4)));
    assert_eq!(place("> $$\n> a +\n> \\nope\n> $$"), (Some(3), Some(2..7)));
    assert_eq!(place("- > $$\n  > a\n  > a + \\nope\n  > $$"), (Some(3), Some(8..13)));
    assert_eq!(place("> $$\n> x\n> y^\n> $$"), (Some(4), Some(3..4)));
}

#[test]
fn a_formula_is_read_in_the_language_of_its_file() {
    let typst = Markdown { notation: Notation::Typst, ..MARKDOWN };
    assert_eq!(read(typst, "$a/b$", 1).doc, {
        let mut latex = read(MARKDOWN, "$\\frac{a}{b}$", 1).doc;
        let Block::Paragraph(inlines) = &mut latex.blocks[0] else { panic!() };
        let Inline::Math(formula) = &mut inlines[0] else { panic!() };
        "a/b".clone_into(&mut formula.typed);
        latex
    });
    assert_eq!(read(typst, "$nope$", 1).notes[0].code(), Code::MathName);
    assert_eq!(read(typst, "$\\frac{a}{b}$", 1).notes[0].code(), Code::MathName);
}

#[test]
fn a_block_called_math_is_a_formula_as_github_has_it() {
    let drawn = read(MARKDOWN, "```math\nx^2\n```\n", 1);
    assert!(matches!(drawn.doc.blocks.as_slice(), [Block::Paragraph(line)]
        if matches!(line.as_slice(), [Inline::Math(formula)] if formula.display)));
    assert_eq!(drawn.notes, []);
    let wrong = read(MARKDOWN, "```math\nx\n\\nope\n```\n", 1);
    assert!(matches!(wrong.doc.blocks.as_slice(), [Block::Code { .. }]));
    assert_eq!(
        wrong.notes.iter().map(|note| (note.code(), note.line)).collect::<Vec<_>>(),
        [(model::Code::MathCommand, Some(3))]
    );
}
