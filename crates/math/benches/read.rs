//! How fast formulas are read, beside the parsers others wrote. Theirs do less: `pulldown-latex` gives events and
//! `typst-syntax` a tree of text, where ink's readers give the parts that are drawn.

use divan::counter::BytesCount;
use divan::{Bencher, black_box};
use model::math::Notation;
use pulldown_latex::{Parser, Storage};

const DEPTH: usize = 32;

/// A formula in both languages.
struct Pair {
    name: &'static str,
    latex: &'static str,
    typst: &'static str,
}

impl std::fmt::Display for Pair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

const PAIRS: &[Pair] = &[
    Pair { name: "letter", latex: "x", typst: "x" },
    Pair { name: "short", latex: "a^2 + b^2 = c^2", typst: "a^2 + b^2 = c^2" },
    Pair {
        name: "quadratic",
        latex: r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
        typst: "x = (-b plus.minus sqrt(b^2 - 4 a c)) / (2 a)",
    },
    Pair {
        name: "integral",
        latex: r"\int_{-\infty}^{\infty} e^{-x^2} \,dx = \sqrt{\pi}",
        typst: "integral_(-oo)^oo e^(-x^2) dif x = sqrt(pi)",
    },
    Pair {
        name: "matrix",
        latex: r"\begin{pmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{pmatrix} \mathbf{v}",
        typst: "mat(cos theta, -sin theta; sin theta, cos theta) bold(v)",
    },
    Pair {
        name: "aligned",
        latex: r"\begin{align} \nabla \cdot \mathbf{E} &= \frac{\rho}{\varepsilon_0} \\ \nabla \times \mathbf{B} &= \mu_0 \left( \mathbf{J} + \varepsilon_0 \frac{\partial \mathbf{E}}{\partial t} \right) \end{align}",
        typst: "nabla dot bold(E) &= rho/epsilon_0 \\ nabla times bold(B) &= mu_0 (bold(J) + epsilon_0 (partial bold(E))/(partial t))",
    },
];

fn main() {
    divan::main();
}

/// Times `read` on a formula.
fn bench<T>(bencher: Bencher<'_, '_>, text: &'static str, read: impl Fn(&'static str) -> T + Sync) {
    bencher.counter(BytesCount::of_str(text)).bench(|| read(black_box(text)));
}

#[divan::bench(args = PAIRS, sample_size = 200)]
fn latex_ink(bencher: Bencher<'_, '_>, pair: &Pair) {
    bench(bencher, pair.latex, |text| ink_math::read(Notation::Latex, text, DEPTH));
}

#[divan::bench(args = PAIRS, sample_size = 200)]
fn latex_pulldown(bencher: Bencher<'_, '_>, pair: &Pair) {
    bench(bencher, pair.latex, |text| Parser::new(text, &Storage::new()).flatten().count());
}

#[divan::bench(args = PAIRS, sample_size = 200)]
fn typst_ink(bencher: Bencher<'_, '_>, pair: &Pair) {
    bench(bencher, pair.typst, |text| ink_math::read(Notation::Typst, text, DEPTH));
}

#[divan::bench(args = PAIRS, sample_size = 200)]
fn typst_syntax(bencher: Bencher<'_, '_>, pair: &Pair) {
    bench(bencher, pair.typst, typst_syntax::parse_math);
}
