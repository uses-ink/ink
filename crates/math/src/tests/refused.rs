use model::Problem;
use model::math::Notation;

use crate::read;

/// What is wrong with a formula: its bytes and the sentence. Each has a sound twin among the cases that are read.
fn all(notation: Notation, cases: &[(&str, &str)]) {
    let wrong = cases.iter().filter_map(|(text, quoted)| {
        let found = match read(notation, text, 32) {
            Ok(_) => "nothing".to_owned(),
            Err(fault) if fault.at == (text.len()..text.len()) => "the end".to_owned(),
            Err(fault) => text.get(fault.at).unwrap_or("half a letter").to_owned(),
        };
        (found != *quoted).then(|| format!("{text}\n  wanted {quoted}\n  got    {found}\n"))
    });
    let wrong: String = wrong.collect();
    assert!(wrong.is_empty(), "{wrong}");
}

#[test]
fn a_mistake_in_latex_is_shown_at_its_place() {
    all(
        Notation::Latex,
        &[
            (r"\frac{1}{", "{"),
            (r"\frac{1}", "the end"),
            (r"\left é x\right)", "é"),
            (r"\big é", "é"),
            (r"\kern99999em", "99999em"),
            (r"\left( x", r"\left"),
            ("x^2^3", "^"),
            ("x_1_2", "_"),
            ("a & b", "&"),
            (r"a \\ b", r"\\"),
            (r"{a \\ b}", r"\\"),
            ("{a & b}", "&"),
            (r"\sqrt{a & b}", "&"),
            ("a}", "}"),
            (r"a \right)", r"\right"),
            (r"\end{matrix}", r"\end"),
            (r"\begin{nope} x \end{nope}", "nope"),
            (r"\begin{matrix} x \end{array}", "array"),
            (r"\begin{matrix} x", r"\begin"),
            (r"\begin{array}{xy} x \end{array}", "xy"),
            (r"\begin{equation} a \\ b \end{equation}", r"\\"),
            (r"\color{#aé123}x", "#aé123"),
            (r"\color{nocolour}x", "nocolour"),
            (r"\hspace{2}", "{2}"),
            (r"\hspace{2furlongs}", "{2furlongs}"),
            (r"\hspace{2}ab", "{2}"),
            (r"\hspace{2f}ab", "{2f}"),
            (r"\left x\right)", "x"),
            (r"\not{ab}", "{ab}"),
            (r"\text{a\b}", r"a\b"),
            (r"\sqrt[3{x}", "["),
            (r"\text{é $x}", "}"),
            (r"\text{é $x}y$", "}"),
            (r"\text{$x \nope$}", r"\nope"),
            (r"\text $x", "$"),
            ("\\text{$x %}\n$}", "$"),
            (r"\operatorname{a$b$}", "a$b$"),
            ("a # b", "#"),
            (r"x^", "the end"),
            (r"x^_2", "_"),
            (r"\frac\displaystyle{1}{2}", r"\displaystyle"),
            (r"\sqrt\color{red}x", r"\color"),
            (r"\sqrt\over", r"\over"),
            (r"a \nope{x}", r"\nope"),
            (r"a \", r"\"),
            (r"\é", r"\é"),
            (r"a \over b \over c", r"\over"),
            (r"a \atop \scriptstyle b \choose c", r"\choose"),
            (r"x\limits_a", r"\limits"),
        ],
    );
}

#[test]
fn a_mistake_in_typst_is_shown_at_its_place() {
    all(
        Notation::Typst,
        &[
            ("a + ab", "ab"),
            ("x /* y", "/"),
            ("/* y", "/"),
            ("frac(1, /* 2)", "/"),
            ("x^/* 2", "/"),
            ("x_1 /* /* 2 */", "/"),
            ("arrow.nope", "arrow.nope"),
            ("#let x = 1", "#"),
            ("x^", "the end"),
            ("/ 2", "/"),
            ("frac(1)", "(1)"),
            ("frac(1, 2, 3)", "(1, 2, 3)"),
            ("sqrt(x", "("),
            ("\"abc", "\""),
            ("mat(delim: #\"x\", 1)", "(delim: #\"x\", 1)"),
            ("mat(augment: #9, 1)", "(augment: #9, 1)"),
            ("cases(nope: #1, 1)", "(nope: #1, 1)"),
            ("accent(x, y)", "(x, y)"),
            ("cancel(x, length: #2)", "(x, length: #2)"),
            ("class(\"nope\", x)", "(\"nope\", x)"),
            ("frac + 1", "frac"),
            ("a $ b", "$"),
        ],
    );
}

#[test]
fn an_unknown_name_is_told_as_it_was_typed() {
    let problem = |notation, text: &str| read(notation, text, 32).unwrap_err().problem;
    assert_eq!(problem(Notation::Latex, r"x \nope{x}"), Problem::MathCommand { name: r"\nope".to_owned() });
    assert_eq!(problem(Notation::Typst, "x nope.a(x)"), Problem::MathName("nope.a".to_owned()));
    for name in ["def", "newcommand", "char", "require", "href", "htmlClass", "input"] {
        let typed = format!("\\{name}");
        assert_eq!(problem(Notation::Latex, &typed), Problem::MathCommand { name: typed.clone() });
    }
}
