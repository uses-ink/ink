use model::math::Notation;
use model::{Formula, Inline, Piece, Token};

use super::Room;

fn code(text: &str) -> Room {
    Room::code(&[Piece { token: None::<Token>, text: text.to_owned() }])
}

#[test]
fn only_what_may_not_fit_takes_the_keys() {
    assert_eq!(code("cargo run\n\nls\n").stop(), None);
    assert_eq!(code("short\ncargo build --release\n").stop(), Some(0));
    assert_eq!(code("\t\t\tx = 1\n").stop(), Some(0));
    let text = |text: &str| vec![Inline::Text(text.to_owned())];
    let rows = [vec![text("flour"), text("500 g")]];
    assert_eq!(Room::table(&[text("what"), text("much")], &rows).stop(), None);
    assert_eq!(Room::table(&[text("what goes in it"), text("how much")], &rows).stop(), Some(0));
}

#[test]
fn a_formula_takes_the_keys_only_where_it_may_not_fit() {
    let stop = |typed: &str| {
        let parts = math::read(Notation::Latex, typed, 100).unwrap();
        Room::formula(&Formula { typed: typed.to_owned(), display: true, parts }).stop()
    };
    for fits in ["x + y", r"\frac{a + b}{c}", r"\sum_{i=0}^{n} i^2", r"a \quad b", r"\sqrt[3]{x}"] {
        assert_eq!(stop(fits), None, "{fits}");
    }
    for wide in [
        "a + b + c + d + e + f + g",
        r"\int_0^1 \frac{x^2}{\sqrt{1+x}} dx = \begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}",
        r"a \hspace{9cm} b",
        r"a \hspace{20em} b",
        r"\text{as wide as a line of words}",
        "MWMWMWMWMWMWMW",
        r"\text{WWWWWWWWWWWWWW}",
        r"x_{MWMWMWM}^{MWMWMWMWMWM}",
        r"{abcdefghijkl}_{abcdefghijkl}",
    ] {
        assert_eq!(stop(wide), Some(0), "{wide}");
    }
}
