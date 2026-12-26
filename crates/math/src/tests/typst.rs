use model::math::Notation;

fn all(cases: &[(&str, &str)]) {
    super::all(Notation::Typst, cases);
}

#[test]
fn letters_numbers_and_names_are_told_apart() {
    all(&[
        ("x y", "x y"),
        ("12.5 x", "12.5 x"),
        ("pi", "π"),
        ("Gamma", "up:Γ"),
        ("epsilon.alt", "ϵ"),
        ("arrow.r.long", "rel:⟶"),
        ("x in RR", "x rel:∈ ℝ"),
        ("dif x", "[room:0.167em up:d] x"),
        ("a quad b", "a room:1em b"),
        ("e\u{301} x", "e\u{301} x"),
        ("∑_i", "movable(large:∑ _i)"),
    ]);
}

#[test]
fn shorthands_are_one_sign() {
    all(&[
        ("a -> b", "a rel:→ b"),
        ("a <= b", "a rel:≤ b"),
        ("a != b", "a rel:≠ b"),
        ("a := b", "a rel:≔ b"),
        ("a <==> b", "a rel:⟺ b"),
        ("1, ..., n", "1 , … , n"),
        ("a - b", "a bin:− b"),
        ("-a * b", "− a bin:∗ b"),
        ("||x||", "‖ x ‖"),
    ]);
}

#[test]
fn a_fraction_takes_what_holds_together_and_drops_its_brackets() {
    all(&[
        ("a/b", "frac(a, b)"),
        ("a/b/c", "frac(frac(a, b), c)"),
        ("(a+b)/c", "frac([a bin:+ b], c)"),
        ("a/(b+c)", "frac(a, [b bin:+ c])"),
        ("[a]/b", "frac([open:[ a close:]], b)"),
        ("a^2/b_1", "frac(beside(a ^2), beside(b _1))"),
        ("f(x)/2", "frac([f [open:( x close:)]], 2)"),
        ("a + b/c", "a bin:+ frac(b, c)"),
        ("n!/2", "frac([n !], 2)"),
        ("((a))/b", "frac([open:( a close:)], b)"),
    ]);
}

#[test]
fn scripts_chain_and_drop_their_brackets() {
    all(&[
        ("x_1^2", "beside(x _1 ^2)"),
        ("x^2_1", "beside(x _1 ^2)"),
        ("x^(a+b)", "beside(x ^[a bin:+ b])"),
        ("x^y^z", "beside(x ^beside(y ^z))"),
        ("x_(i_j)", "beside(x _beside(i _j))"),
        ("x^y' _z", "beside(x _z ^[y ′])"),
        ("x /**/ ^2 /**/ _1", "beside(x _1 ^2)"),
        ("x'", "[x ′]"),
        ("x'^2", "beside([x ′] ^2)"),
        ("f'(x)", "[f ′] [open:( x close:)]"),
        ("f_1(x)", "beside(f _1) [open:( x close:)]"),
        ("sum_(i=0)^n", "movable(large:∑ _[i rel:= 0] ^n)"),
        ("integral_0^1", "beside(large:∫ _0 ^1)"),
        ("lim_(x->0)", "movable(fn:lim _[x rel:→ 0])"),
        ("limits(sum)_i", "around(large:∑ _i)"),
        ("scripts(sum)_i", "beside(large:∑ _i)"),
        ("attach(x, t: 1, br: 2)", "around(beside(x _2) ^1)"),
    ]);
}

#[test]
fn brackets_grow_and_may_be_of_two_kinds() {
    all(&[
        ("(a/b]", "[open:(! frac(a, b) close:]!]"),
        ("(hat(x) + y^2)", "[open:( around(x ^\u{302}) bin:+ beside(y ^2) close:)]"),
        ("(sum x)", "[open:(! large:∑ x close:)!]"),
        ("(a)", "[open:( a close:)]"),
        ("[0, 1)", "[open:[ 0 , 1 close:)]"),
        ("[|a|]", "[open:⟦ a close:⟧]"),
        ("(a", "[open:( a]"),
        ("a /* /* b */ c */ d", "a d"),
        ("a /* b */ c", "a c"),
        ("a)", "a close:)"),
        ("sin(x)", "[fn:sin [open:( x close:)]]"),
        ("2 sin x", "2 room:0.167em fn:sin room:0.167em x"),
        ("abs(x)", "[open:| x close:|]"),
        ("norm(x)", "[open:‖ x close:‖]"),
        ("floor(x/2)", "[open:⌊! frac(x, 2) close:⌋!]"),
        ("lr(|x|)", "[| x |]"),
        ("bracket.l(x)", "[open:[ x close:]]"),
    ]);
}

#[test]
fn words_have_room_around_them_and_letters_have_none() {
    all(&[
        ("x \"if\" y", "x room:0.25em \"if\" room:0.25em y"),
        ("x\"if\"y", "x \"if\" y"),
        ("\"12.5\"", "12.5"),
        (r#""a\"b""#, "\"a\"b\""),
        (r"\#a", "# a"),
        (r"\n\t\r", "n t r"),
        (r#""a\nb\u{6e}""#, "\"a bn\""),
        ("a // note\n b", "a b"),
        ("a /* note */ b", "a b"),
    ]);
}

#[test]
fn functions_do_what_they_do_in_typst() {
    all(&[
        ("frac(a, b)", "frac(a, b)"),
        ("binom(n, k)", "[open:(! stack(n, k) close:)!]"),
        ("sqrt(x)", "root(x)"),
        ("root(3, x)", "root(x, 3)"),
        ("√x", "root(x)"),
        ("∛(a+b)", "root([a bin:+ b], 3)"),
        ("bold(x)", "𝒙"),
        ("bold(\"x\")", "\"𝐱\""),
        ("italic(\"x\")", "\"𝑥\""),
        ("bold(upright(x))", "𝐱"),
        ("bb(R)", "ℝ"),
        ("cal(L) frak(g)", "ℒ\u{fe00} 𝔤"),
        ("upright(x)", "up:x"),
        ("hat(x)", "around(x ^\u{302})"),
        ("hat(x y)", "around([x y] ^\u{302}!)"),
        ("underline(x)", "under(x)"),
        ("arrow(x)", "around(x ^→)"),
        ("accent(x, tilde)", "around(x ^\u{303})"),
        ("overline(x)", "over(x)"),
        ("underbrace(x, n)", "around(around(x _⏟!) _n)"),
        ("overbrace(x)", "around(x ^⏞!)"),
        ("op(\"argmax\", limits: #true)_x", "movable(fn:argmax _x)"),
        ("class(\"relation\", x)", "rel:x"),
        ("bold(class(\"relation\", x))", "rel:𝒙"),
        ("display(sum)", "large:0(large:∑)"),
        ("frac(a, b,)", "frac(a, b)"),
    ]);
}

#[test]
fn tables() {
    all(&[
        ("a &= b \\\n c &= d", "pairs(a & rel:= b ; c & rel:= d)"),
        ("a \\ b", "lines(a ; b)"),
        ("a \\", "a"),
        ("mat(1, 2; 3, 4)", "[open:(! loose(1 & 2 ; 3 & 4) close:)!]"),
        ("mat(1, 2; 3, 4;)", "[open:(! loose(1 & 2 ; 3 & 4) close:)!]"),
        ("mat(delim: \"[\", 1)", "[open:[! loose(1) close:]!]"),
        ("mat(delim: #none, 1)", "loose(1)"),
        ("mat(delim: \"||\", 1)", "[open:‖! loose(1) close:‖!]"),
        ("mat(align: #right, 1)", "[open:(! loose(>1) close:)!]"),
        ("mat(augment: #1, 1, 2)", "[open:(! loose(]1 & 2) close:)!]"),
        ("mat(augment: #-1, 1, 2)", "[open:(! loose(]1 & 2) close:)!]"),
        ("vec(1, 2)", "[open:(! loose(1 ; 2) close:)!]"),
        ("cases(1 \"if\" x, 0)", "[open:{! loose(<1 room:0.25em \"if\" room:0.25em x ; <0)]"),
        ("cases(1 &x, 0 &y)", "[open:{! loose(<1 & <x ; <0 & <y)]"),
        ("cases(delim: \"\\{\", 1)", "[open:{! loose(<1)]"),
        ("cancel(x)", "struck:Up(x)"),
        ("cancel(x, inverted: #true)", "struck:Down(x)"),
        ("cancel(x, inverted: #true, cross: #true)", "struck:Cross(x)"),
        ("cancel(x, cross: #false)", "struck:Up(x)"),
        ("cases(reverse: #true, 1)", "[loose(<1) close:}!]"),
    ]);
}
