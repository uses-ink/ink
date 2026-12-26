//! The same formulas read by the parsers others wrote: what `pulldown-latex` finds in one, in order, and how the
//! parser of Typst itself puts one together.

use model::math::{Notation, Part, Script, Sign};
use proptest::prelude::*;
use pulldown_latex::event::{Content, Event, Grouping};
use pulldown_latex::{Parser, Storage};
use typst_syntax::{SyntaxKind, SyntaxNode};

use crate::read;

/// Every sign and letter of a formula, in the order they are typed.
fn letters(parts: &[Part], out: &mut String) {
    for part in parts {
        match part {
            Part::Name(text, _) | Part::Number(text) | Part::Words(text) | Part::Sign(Sign { text, .. }) => {
                out.push_str(text);
            }
            Part::Space(_) | Part::Strut(_) => {}
            Part::Row(parts) | Part::Styled(_, parts) => letters(parts, out),
            Part::Fraction(fraction) => {
                letters(std::slice::from_ref(&fraction.over), out);
                letters(std::slice::from_ref(&fraction.under), out);
            }
            Part::Root { of, .. } => letters(std::slice::from_ref(of), out),
            Part::Script(script) => {
                let Script { of, low, high, .. } = &**script;
                letters(std::slice::from_ref(of), out);
                low.iter().chain(high).for_each(|part| letters(std::slice::from_ref(part), out));
            }
            Part::Table(_, rows) => rows.iter().flatten().for_each(|cell| letters(&cell.parts, out)),
        }
    }
}

/// The same from `pulldown-latex`; none when it refuses the formula.
fn pulled(text: &str) -> Option<String> {
    let storage = Storage::new();
    let mut out = String::new();
    let mut closing = Vec::new();
    for event in Parser::new(text, &storage) {
        match event.ok()? {
            Event::Content(Content::Text(text) | Content::Number(text) | Content::Function(text)) => out.push_str(text),
            Event::Content(
                Content::Ordinary { content, .. }
                | Content::LargeOp { content, .. }
                | Content::BinaryOp { content, .. }
                | Content::Delimiter { content, .. }
                | Content::Punctuation(content),
            ) => out.push(content),
            Event::Content(Content::Relation { content, .. }) => {
                out.push_str(std::str::from_utf8(content.encode_utf8_to_buf(&mut [0; 8])).unwrap());
            }
            Event::Begin(Grouping::LeftRight(open, close)) => {
                out.extend(open);
                closing.push(close);
            }
            Event::Begin(_) => closing.push(None),
            Event::End => out.extend(closing.pop().flatten()),
            _ => {}
        }
    }
    Some(out)
}

fn drawn(text: &str) -> Option<String> {
    let mut out = String::new();
    letters(&read(Notation::Latex, text, 64).ok()?, &mut out);
    Some(out)
}

/// Commands ink has another sign for than `pulldown-latex`.
const OWN: &[&str] = &["Angstrom", "mu", "|"];

#[test]
fn every_sign_is_the_one_pulldown_latex_has_but_for_those_of_ink() {
    let differ = |name: &&str| pulled(&format!("\\{name}")) != drawn(&format!("\\{name}"));
    let mut found: Vec<_> = crate::latex::signs().filter(differ).collect();
    found.sort_unstable();
    assert_eq!(found, OWN);
}

/// `LaTeX` both read, though `pulldown-latex` refuses a `\middle` after a fraction; scripts are left out, since the order of two is another.
fn latex() -> impl Strategy<Value = String> {
    let signs: Vec<_> = crate::latex::signs().filter(|name| !OWN.contains(name)).collect();
    let sign = prop::sample::select(signs).prop_map(|name| format!("\\{name} "));
    let typed = prop::sample::select(vec!["a", "z", "1", "2.5", "+", "=", "(", ")", "[", "]", "|", ",", "<", "/", "é"]);
    let leaf = prop_oneof![sign, typed.prop_map(str::to_owned)];
    leaf.prop_recursive(5, 60, 4, |inner| {
        let two = (inner.clone(), inner.clone());
        prop_oneof![
            4 => two.clone().prop_map(|(a, b)| format!("{a} {b}")),
            1 => two.clone().prop_map(|(a, b)| format!("\\frac{{{a}}}{{{b}}}")),
            1 => two.clone().prop_map(|(a, b)| format!("\\left({a}\\middle|{b}\\right]")),
            1 => two.prop_map(|(a, b)| format!("\\begin{{matrix}}{a}&{b}\\\\{{}} {b}\\end{{matrix}}")),
            1 => inner.clone().prop_map(|a| format!("\\sqrt{{{a}}}")),
            1 => inner.clone().prop_map(|a| format!("{{\\displaystyle {a}}}")),
            1 => inner.prop_map(|a| format!("{{{a}}}")),
        ]
    })
}

/// How parts are put together, with nothing of how they look.
fn tree(part: &Part) -> String {
    match part {
        Part::Name(text, _) | Part::Number(text) | Part::Words(text) | Part::Sign(Sign { text, .. }) => {
            text.replace('−', "-").replace('∗', "*")
        }
        Part::Row(parts) => parts.iter().map(tree).collect(),
        Part::Fraction(fraction) => format!("{{{}/{}}}", tree(&fraction.over), tree(&fraction.under)),
        Part::Root { of, .. } => format!("√{{{}}}", tree(of)),
        Part::Script(script) => {
            let side = |mark: char, part: &Option<Part>| part.as_ref().map(|part| format!("{mark}{}", tree(part)));
            let (low, high) = (side('_', &script.low), side('^', &script.high));
            format!("{{{}{}{}}}", tree(&script.of), low.unwrap_or_default(), high.unwrap_or_default())
        }
        _ => String::new(),
    }
}

/// The same from the tree of Typst.
fn grown(node: &SyntaxNode) -> String {
    let children = |node: &SyntaxNode| -> String { node.children().map(grown).collect() };
    match node.kind() {
        SyntaxKind::Space | SyntaxKind::LeftParen | SyntaxKind::RightParen => String::new(),
        SyntaxKind::MathPrimes => match node.len() {
            1 => "′".to_owned(),
            2 => "″".to_owned(),
            3 => "‴".to_owned(),
            4 => "⁗".to_owned(),
            more => "′".repeat(more),
        },
        SyntaxKind::MathFrac => {
            let mut sides = node.children().filter(|node| node.kind() != SyntaxKind::Space);
            let (over, _, under) = (sides.next().unwrap(), sides.next(), sides.next().unwrap());
            format!("{{{}/{}}}", grown(over), grown(under))
        }
        SyntaxKind::MathRoot => format!("√{{{}}}", node.children().skip(1).map(grown).collect::<String>()),
        SyntaxKind::MathAttach => {
            let (mut low, mut high, mut primes, mut to) = (None, None, String::new(), None);
            let mut parts = node.children().filter(|node| node.kind() != SyntaxKind::Space);
            let of = grown(parts.next().unwrap());
            for part in parts {
                match (part.kind(), to) {
                    (SyntaxKind::Hat | SyntaxKind::Underscore, _) => to = Some(part.kind()),
                    (SyntaxKind::MathPrimes, None) => primes = grown(part),
                    (_, Some(SyntaxKind::Hat)) => high = Some(grown(part)),
                    _ => low = Some(grown(part)),
                }
            }
            let side = |mark: char, text: Option<String>| text.map(|text| format!("{mark}{text}")).unwrap_or_default();
            match (low.is_some(), high.is_some()) {
                (false, false) => of + &primes,
                (true, false) => format!("{{{of}{}}}{primes}", side('_', low)),
                _ => format!("{{{of}{primes}{}{}}}", side('_', low), side('^', high)),
            }
        }
        _ if node.children().len() == 0 => node.leaf_text().to_string(),
        _ => children(node),
    }
}

/// Pieces Typst puts together by how tightly each holds. Two letters side by side would be one name, and two strokes a
/// comment.
fn typst() -> impl Strategy<Value = String> {
    let piece = prop::sample::select(vec![
        "a", "b", "f", "1", "2.5", "é", "+", "-", "*", "/", "/", "^", "^", "_", "_", "'", "''", "!", "(", "(", ")",
        ")", "[", "]", "√", ",", " ", " ",
    ]);
    let apart = |mut text: String, piece: &str| {
        let letters = text.ends_with(char::is_alphanumeric) && piece.starts_with(char::is_alphanumeric);
        let strokes = text.ends_with(['/', '*']) && piece.starts_with(['/', '*']);
        text.push_str(if letters || strokes { " " } else { "" });
        text + piece
    };
    prop::collection::vec(piece, 1..16).prop_map(move |pieces| pieces.into_iter().fold(String::new(), apart))
}

proptest! {
    #[test]
    fn latex_has_the_signs_pulldown_latex_finds(text in latex()) {
        if let Some(wanted) = pulled(&text) {
            prop_assert_eq!(drawn(&text), Some(wanted), "{}", text);
        }
    }

    #[test]
    fn typst_is_put_together_as_typst_does_it(text in typst()) {
        let wanted = typst_syntax::parse_math(&text);
        let read = read(Notation::Typst, &text, 64);
        prop_assert_eq!(read.is_err(), wanted.diagnosis().errors, "{}: {:?}", text, read);
        if let Ok(parts) = read {
            let ours: String = parts.iter().map(tree).collect();
            prop_assert_eq!(ours, grown(&wanted), "{}", text);
        }
    }
}
