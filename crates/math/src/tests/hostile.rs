//! What a writer could send to end a build or to hold it up.

use model::math::{Notation, Part};
use model::{Code, Problem};

use crate::{Fault, read};

const DEPTH: usize = 32;

fn nested(open: &str, close: &str, by: usize) -> String {
    [&open.repeat(by), "x", &close.repeat(by)].concat()
}

/// What opens and what closes it, for everything that holds something else.
const LATEX: [(&str, &str); 17] = [
    ("{", "}"),
    (r"\sqrt ", ""),
    (r"\hat ", ""),
    (r"\not ", ""),
    (r"\mathbf ", ""),
    ("x^{", "}"),
    (r"\frac x{", "}"),
    (r"\frac{", "}x"),
    (r"\left(", r"\right)"),
    (r"\sqrt[", "]x"),
    (r"\displaystyle ", ""),
    (r"\color{red}", ""),
    (r"{x\over ", "}"),
    (r"\begin{matrix}", r"\end{matrix}"),
    (r"\begin{equation}", r"\end{equation}"),
    (r"\substack{", "}"),
    (r"\begingroup ", r"\endgroup "),
];

const TYPST: [(&str, &str); 15] = [
    ("(", ")"),
    ("[", ")"),
    ("(", ""),
    ("x^", ""),
    ("x_(", ")"),
    ("sqrt(", ")"),
    ("√", ""),
    ("mat(", ")"),
    ("bold(", ")"),
    ("a/(", ")"),
    ("a/", ""),
    ("x!", "!"),
    ("x'_", ""),
    ("f(", ")"),
    ("cases(x, ", ")"),
];

fn kinds() -> impl Iterator<Item = (Notation, &'static str, &'static str)> {
    let latex = LATEX.iter().map(|(open, close)| (Notation::Latex, *open, *close));
    latex.chain(TYPST.iter().map(|(open, close)| (Notation::Typst, *open, *close)))
}

#[test]
fn what_nests_too_deep_is_refused_and_what_does_not_is_read() {
    for (notation, open, close) in kinds() {
        let shallow = read(notation, &nested(open, close, DEPTH / 2 - 1), DEPTH);
        assert!(shallow.is_ok(), "{open}: {shallow:?}");
        let deep = read(notation, &nested(open, close, 100_000), DEPTH).unwrap_err();
        assert_eq!(deep.problem, Problem::MathBig, "{open}");
    }
}

#[test]
fn as_deep_as_it_goes_fits_a_small_stack() {
    let run = || {
        for (notation, open, close) in kinds() {
            for by in [DEPTH / 2 - 1, DEPTH - 1, DEPTH, 1000] {
                let _ = read(notation, &nested(open, close, by), DEPTH);
            }
        }
    };
    std::thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
}

/// How long the parts of a formula are, all of them.
fn size(parts: &[Part]) -> usize {
    parts.iter().map(part_size).sum()
}

fn part_size(part: &Part) -> usize {
    1 + match part {
        Part::Name(..) | Part::Number(_) | Part::Words(_) | Part::Sign(_) | Part::Space(_) | Part::Strut(_) => 0,
        Part::Row(parts) | Part::Styled(_, parts) => size(parts),
        Part::Fraction(fraction) => part_size(&fraction.over) + part_size(&fraction.under),
        Part::Root { of, degree } => part_size(of) + degree.as_deref().map_or(0, part_size),
        Part::Script(script) => {
            part_size(&script.of) + [&script.low, &script.high].into_iter().flatten().map(part_size).sum::<usize>()
        }
        Part::Table(_, rows) => rows.iter().flatten().map(|cell| 1 + size(&cell.parts)).sum(),
    }
}

/// Pieces that, said over and over, would take the square of their length in a reader that looks back or ahead: the
/// test would be ended for taking too long.
const REPEATED: [(Notation, &str); 28] = [
    (Notation::Latex, "x"),
    (Notation::Latex, "1"),
    (Notation::Latex, " "),
    (Notation::Latex, r"\,"),
    (Notation::Latex, r"\,+"),
    (Notation::Latex, "+"),
    (Notation::Latex, "'"),
    (Notation::Latex, "%"),
    (Notation::Latex, "{"),
    (Notation::Latex, "[x"),
    (Notation::Latex, r"\text{"),
    (Notation::Latex, r"\text{a}"),
    (Notation::Latex, "x_1^2"),
    (Notation::Latex, r"\sin "),
    (Notation::Latex, "e\u{301}"),
    (Notation::Typst, "x"),
    (Notation::Typst, "x "),
    (Notation::Typst, "1"),
    (Notation::Typst, " "),
    (Notation::Typst, "'"),
    (Notation::Typst, "a/"),
    (Notation::Typst, "a/b "),
    (Notation::Typst, "\""),
    (Notation::Typst, "/*"),
    (Notation::Typst, "x.a"),
    (Notation::Typst, "& "),
    (Notation::Typst, "x,"),
    (Notation::Typst, "e\u{301} "),
];

#[test]
fn a_long_formula_makes_no_more_than_its_length() {
    let mut refused = Vec::new();
    for (notation, piece) in REPEATED {
        let text = piece.repeat((1 << 16) / piece.len());
        match read(notation, &text, DEPTH) {
            Ok(parts) => assert!(size(&parts) <= 4 * text.len(), "{piece}"),
            Err(Fault { problem, .. }) => refused.push((notation, piece, Code::from(&problem))),
        }
    }
    let wanted = [
        (Notation::Latex, "{", Code::MathBig),
        (Notation::Latex, r"\text{", Code::MathSyntax),
        (Notation::Typst, "x", Code::MathName),
        (Notation::Typst, "a/", Code::MathBig),
        (Notation::Typst, "/*", Code::MathSyntax),
        (Notation::Typst, "x.a", Code::MathName),
    ];
    assert_eq!(refused, wanted);
}
