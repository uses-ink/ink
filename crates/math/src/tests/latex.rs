mod shape;

use model::math::Notation;

fn all(cases: &[(&str, &str)]) {
    super::all(Notation::Latex, cases);
}

#[test]
fn a_sign_between_two_parts_has_room_and_one_alone_has_none() {
    all(&[
        ("a+b", "a bin:+ b"),
        ("-x", "− x"),
        ("a=-b", "a rel:= − b"),
        ("(a)-b", "open:( a close:) bin:− b"),
        ("x^+", "beside(x ^+)"),
        ("x^{2+}", "beside(x ^[2 +])"),
        ("a+", "a +"),
        (r"a\,+b", "a room:0.167em bin:+ b"),
        (r"\,+b", "room:0.167em + b"),
        ("a<b>c", "a rel:< b rel:> c"),
        ("n!", "n !"),
        ("a:b,c;d", "a rel:: b , c ; d"),
    ]);
}

#[test]
fn a_function_stands_apart_from_what_it_is_called_on() {
    all(&[
        (r"\sin x", "fn:sin room:0.167em x"),
        (r"\sin(x)", "fn:sin open:( x close:)"),
        (r"2\log_2 x", "2 room:0.167em beside(fn:log _2) room:0.167em x"),
        (r"\operatorname{Hom}(A)", "fn:Hom open:( A close:)"),
        (r"\operatorname*{argmax}_x", "movable(fn:argmax _x)"),
        (r"\lim_{x\to0}", "movable(fn:lim _[x rel:→ 0])"),
        (r"\sin\left(x\right)", "fn:sin [open:( x close:)]"),
    ]);
}

#[test]
fn numbers_are_whole_and_a_dot_at_their_end_is_not_theirs() {
    all(&[
        ("12.5", "12.5"),
        ("12.", "12 ."),
        (".5", ". 5"),
        ("1,000", "1 , 000"),
        ("x^10", "beside(x ^1) 0"),
        (r"\frac12", "frac(1, 2)"),
        (r"\mathbf{12}", "𝟏𝟐"),
    ]);
}

#[test]
fn scripts_and_primes_take_one_part_each_in_any_order() {
    all(&[
        ("x_1^2", "beside(x _1 ^2)"),
        ("x^2_1", "beside(x _1 ^2)"),
        ("x'", "[x ′]"),
        ("x''", "[x ″]"),
        ("x'''''", "[x ′′′′′]"),
        ("x'^2_1", "beside([x ′] _1 ^2)"),
        ("x _ 1", "beside(x _1)"),
        (r"x^\frac12", "beside(x ^frac(1, 2))"),
        ("{}_1x", "beside([] _1) x"),
        ("_1x", "beside([] _1) x"),
        (r"{x^2}^3", "beside(beside(x ^2) ^3)"),
        ("x^{}", "beside(x ^[])"),
    ]);
}

#[test]
fn where_the_scripts_of_a_sum_go_is_said_or_left_to_the_place() {
    all(&[
        (r"\sum_i^n", "movable(large:∑ _i ^n)"),
        (r"\int_0^1", "beside(large:∫ _0 ^1)"),
        (r"\int\limits_0^1", "around(large:∫ _0 ^1)"),
        (r"\sum\nolimits_i", "beside(large:∑ _i)"),
        (r"\sum_i\limits", "around(large:∑ _i)"),
        (r"\sin\limits_x", "around(fn:sin _x)"),
        (r"\mathop{x}\limits_y", "around(large:x _y)"),
        (r"\intop_0", "movable(large:∫ _0)"),
        ("∑_i", "movable(large:∑ _i)"),
        ("∮_i", "beside(large:∮ _i)"),
    ]);
}

#[test]
fn fonts_are_letters_of_their_own_and_end_with_their_group() {
    all(&[
        (r"\mathbf{v}w", "𝐯 w"),
        (r"\mathbb{R}", "ℝ"),
        (r"\mathbb R", "ℝ"),
        (r"\mathcal{L}", "ℒ"),
        (r"\mathrm{d}", "up:d"),
        (r"\Gamma\gamma", "up:Γ γ"),
        (r"{\bf a b} c", "[𝐚 𝐛] c"),
        (r"\boldsymbol{\alpha}", "𝜶"),
        (r"\mathbf{\mathit{x}y}", "[𝑥 𝐲]"),
        (r"\mathbf{a+\frac{b}{c}}", "[𝐚 bin:+ frac(𝐛, 𝐜)]"),
        ("é", "é"),
        ("e\u{301}x", "e\u{301} x"),
    ]);
}

#[test]
fn words_keep_the_spaces_at_their_ends_and_signs_after_a_backslash() {
    all(&[
        (r"\text{ if }", "\"~if~\""),
        (r"\text{50\% <b>}", "\"50% <b>\""),
        (r"\text{a{b}c}", "\"abc\""),
        (r"\text{a\}b}", "\"a}b\""),
        (r"\textbf{a b}", "\"𝐚 𝐛\""),
        (r"\text{ }", "\"~\""),
        (r"\text{}", "\"\""),
        (r"\text x", "\"x\""),
        (r"\text{if $x_1$ is \$5}", "[\"if~\" beside(x _1) \"~is $5\"]"),
        (r"\text{$a$$b$}", "[a b]"),
        (r"\textbf{$x$ b}", "[x \"~𝐛\"]"),
        (r"\text{a $\text{b $c$}$}d", "[\"a~\" [\"b~\" c]] d"),
        (r"\cancel{x}y", "struck:Up(x) y"),
        (r"\bcancel{x}\xcancel y", "struck:Down(x) struck:Cross(y)"),
        (r"\ ", "\"~\""),
        ("a~b", "a \"~\" b"),
    ]);
}

#[test]
fn what_mathml_cannot_say_is_left_out() {
    all(&[
        (r"a\!b", "a b"),
        (r"\mathstrut", "strut:0.7em:"),
        (r"\Space{1em}{2em}{3em}", "[room:1em strut:2em:3em]"),
        (r"a\nonumber b", "a b"),
        (r"a\hspace{-1em}b", "a b"),
        ("", ""),
        (" % note", ""),
    ]);
}

#[test]
fn a_command_takes_a_command_and_what_that_takes() {
    all(&[
        (r"\sqrt\mathbf x", "root(𝐱)"),
        (r"x^\mathbf 2", "beside(x ^𝟐)"),
        (r"\frac\frac1234", "frac(frac(1, 2), 3) 4"),
        (r"\hat\hat x", "around(around(x ^^) ^^)"),
        (r"a \not= b", "a rel:=\u{338} b"),
        (r"\not\in", "rel:∈\u{338}"),
        (r"a \mathrel{R} b", "a rel:R b"),
        (r"a % b", "a"),
        ("a % b\n c", "a c"),
        (r"a \pmod n", "a [room:1em open:( fn:mod room:0.167em n close:)]"),
        (r"a,\dots,b", "a , … , b"),
        (r"a+\dots+b", "a bin:+ ⋯ bin:+ b"),
    ]);
}
