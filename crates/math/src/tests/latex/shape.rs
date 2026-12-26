use super::all;

#[test]
fn accents_and_braces_stand_over_what_they_cover() {
    all(&[
        (r"\hat x", "around(x ^^)"),
        (r"\vec{ab}", "around([a b] ^→)"),
        (r"\widehat{ab}", "around([a b] ^\u{302}!)"),
        (r"\underline{ab}", "under([a b])"),
        (r"\overline{ab}", "over([a b])"),
        (r"\underbrace{x}_{n}", "around(around(x _⏟!) _n)"),
        (r"\hat x_1", "beside(around(x ^^) _1)"),
        (r"\xrightarrow[a]{b}", "around(rel:→! _a ^b)"),
        (r"\overset{a}{=}", "around(rel:= ^a)"),
        (r"\underset{a}{=}", "around(rel:= _a)"),
    ]);
}

#[test]
fn fractions_and_roots_take_two_parts_and_one() {
    all(&[
        (r"\frac{a}{b}", "frac(a, b)"),
        (r"\frac a b", "frac(a, b)"),
        (r"\dfrac12", "large:0(frac(1, 2))"),
        (r"\binom nk", "[open:(! stack(n, k) close:)!]"),
        (r"a \over b", "frac(a, b)"),
        (r"{a \over b} \over c", "frac(frac(a, b), c)"),
        (r"a \over {b \over c}", "frac(a, frac(b, c))"),
        (r"{n \choose k} x", "[open:(! stack(n, k) close:)!] x"),
        (r"\sqrt x", "root(x)"),
        (r"\sqrt[3]{x+1}", "root([x bin:+ 1], 3)"),
        (r"\sqrt{[a]}", "root([open:[ a close:]])"),
        (r"\genfrac{(}{)}{0pt}{1}{a}{b}", "[open:(! small:0(stack(a, b)) close:)!]"),
        (r"\genfrac{}{}{}{}ab", "frac(a, b)"),
    ]);
}

#[test]
fn brackets_grow_when_told_to_and_when_there_is_need() {
    all(&[
        (r"\left(\frac ab\right)", "[open:(! frac(a, b) close:)!]"),
        (r"\left(x^2_1\middle|\sum\right)", "[open:(! beside(x _1 ^2) |! large:∑ close:)!]"),
        (r"\left(\overbrace x\right)", "[open:(! around(x ^⏞!) close:)!]"),
        (r"\left(\hat x+\mathbf{ab}\right)", "[open:( around(x ^^) bin:+ [𝐚 𝐛] close:)]"),
        (r"(\frac ab)", "open:( frac(a, b) close:)"),
        (r"\left(x\right)", "[open:( x close:)]"),
        (r"\left.x\right|", "[x close:|]"),
        (r"\left\{x\middle|y\right\}", "[open:{ x | y close:}]"),
        (r"\left<x\right>", "[open:⟨ x close:⟩]"),
        (r"\left]x\right[", "[open:] x close:[]"),
        (r"\left\uparrow x\right\rfloor", "[open:↑ x close:⌋]"),
        (r"\big(x\Bigr)", "open:(!1.2em x close:)!1.8em"),
    ]);
}

#[test]
fn a_style_holds_for_the_rest_of_its_group() {
    all(&[
        (r"{\color{red} a b} c", "ink:#ff0000(a b) c"),
        (r"a \displaystyle b", "a large:0(b)"),
        (r"\scriptstyle a \over b", "small:1(frac(a, b))"),
        (r"\textcolor{#0f0}{a}b", "ink:#00ff00(a) b"),
        (r"\textcolor{Maroon}a", "ink:#af3235(a)"),
        (r"\textcolor{RED}a", "ink:#ff0000(a)"),
        (r"\colorbox{blue}{a b}", "paper:#0000ff(\"a b\")"),
        (r"\boxed{x}", "framed(x)"),
        (r"{\bf a \color{red} b}", "[𝐚 ink:#ff0000(𝐛)]"),
    ]);
}

#[test]
fn tables_have_rows_of_cells_and_no_empty_last_row() {
    all(&[
        (r"\begin{align} a &= b \\ c &= d \\ \end{align}", "pairs(a & rel:= b ; c & rel:= d)"),
        (r"\begin{align*}a\end{align*}", "pairs(a)"),
        (r"\begin{alignat}{2} a &= b\end{alignat}", "pairs(a & rel:= b)"),
        (r"\begin{gather} a \\ b \end{gather}", "lines(a ; b)"),
        (r"\begin{equation} a b \end{equation}", "[a b]"),
        (r"\begin{matrix} a & b \\ c & d \end{matrix}", "loose(a & b ; c & d)"),
        (r"\begin{pmatrix} 1 \\ 2 \end{pmatrix}", "[open:(! loose(1 ; 2) close:)!]"),
        (r"\begin{pmatrix*}[r] 1 \\ 2 \end{pmatrix*}", "[open:(! loose(>1 ; >2) close:)!]"),
        (r"\begin{cases} 1 & x \\ 0 & y \end{cases}", "[open:{! loose(<1 & <x ; <0 & <y)]"),
        (r"\begin{dcases} 1 \end{dcases}", "[open:{! wide(<1)]"),
        (r"\begin{rcases} 1 \end{rcases}", "[loose(<1) close:}!]"),
        (r"\begin{array}{|l|r}\hline a & b \\ \hline c & d \\ \hline\end{array}", "loose(<¯[]a & >¯b ; <¯[]_c & >¯_d)"),
        (r"\begin{array}{:c||c} a \end{array}", "loose([]a)"),
        (r"\sum_{\substack{a \\ b}}", "movable(large:∑ _tight(a ; b))"),
        (r"\begin{subarray}{l} a \\ b \end{subarray}", "tight(<a ; <b)"),
        (r"\begin{matrix} a \\[2pt] b \end{matrix}", "loose(a strut::1.993pt ; b)"),
        (r"\begin{matrix} a \\ [b] \end{matrix}", "loose(a ; open:[ b close:])"),
        (r"\begin{matrix}\end{matrix}", "loose()"),
        (r"\begin{matrix}\begin{matrix}a&b\end{matrix}&c\end{matrix}", "loose(loose(a & b) & c)"),
    ]);
}
