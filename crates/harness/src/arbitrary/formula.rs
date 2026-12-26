use proptest::prelude::*;
use proptest::sample::select;

const TEX: &[&str] = &[
    "x",
    "12",
    "+",
    "-",
    "=",
    "\\sum",
    "\\sin",
    "\\not",
    "\\not=",
    "\\alpha",
    "\\mathbf{v}",
    "\\color{red}",
    "\\sqrt",
    "\\hat",
    "^",
    "_",
    "&",
    "\\\\",
    "{",
    "}",
    "\\text{a <b> }",
    "\\,",
    "\\big(",
    "\\displaystyle",
    "\\nope",
    "\\color{#aé123}",
    "\\begin{alignat}{é}",
    "é",
    "#",
    "\\char",
    "é",
    "\\begin{matrix}",
    "\\end{matrix}",
    "\\hspace{-1em}",
    "\\hline",
    "|",
    "'",
];

const TYPST: &[&str] = &[
    "x",
    "12",
    "+",
    "-",
    "=",
    "sum",
    "sin",
    "alpha",
    "bold(v)",
    "nope",
    "sqrt(",
    ")",
    "(",
    "[",
    "^",
    "_",
    "/",
    "&",
    "\\ ",
    "'",
    "!",
    "\"a <b>\"",
    "\"",
    "#",
    "#none",
    "delim:",
    ",",
    ";",
    "vec(1, 2)",
    "mat(1, 2; 3)",
    "cases(",
    "é",
    "->",
    "|",
    "hat(",
];

/// Bits of `LaTeX` or of Typst in any order: most are wrong somewhere, some are whole.
pub fn formula() -> impl Strategy<Value = String> {
    let whole = select(TEX).prop_map(str::to_owned).boxed();
    let nested = whole.prop_recursive(3, 12, 3, |inner| {
        let two = (inner.clone(), inner.clone());
        prop_oneof![
            two.clone().prop_map(|(a, b)| format!("\\frac{{{a}}}{{{b}}}")),
            two.clone().prop_map(|(a, b)| format!("{{{a}}}_{{{b}}}")),
            two.clone().prop_map(|(a, b)| format!("\\begin{{cases}}{a}&{b}\\\\{b}\\end{{cases}}")),
            two.prop_map(|(a, b)| format!("{a} {b}")),
            inner.prop_map(|a| format!("\\left({a}\\right|")),
        ]
    });
    prop_oneof![
        3 => nested,
        1 => proptest::collection::vec(select(TEX), 1..8).prop_map(|bits| bits.concat()),
        2 => proptest::collection::vec(select(TYPST), 1..8).prop_map(|bits| bits.join(" ")),
        1 => proptest::collection::vec(select(TYPST), 1..8).prop_map(|bits| bits.concat()),
    ]
}
