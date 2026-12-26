use crate::names::names;
use crate::room;
use codex::styling::MathVariant::{self, Chancery, DoubleStruck, Fraktur, Monospace, Plain, Roundhand, SansSerif};
use model::math::Place::{self, Around, Beside, Movable};
use model::math::Style;

use Named::{Function as F, Operator as N, Room as W};

/// What a name of Typst's math is, when it is no symbol.
#[derive(Clone, Copy)]
pub enum Named {
    /// A name that is called on what follows, and where its scripts go.
    Operator(&'static str, Place),
    /// Room, in m.
    Room(f64),
    /// The d of an integral.
    Differential(&'static str),
    /// What takes arguments.
    Function(Function),
}

/// A function of Typst's math.
#[derive(Clone, Copy)]
pub enum Function {
    Variant(MathVariant),
    Bold,
    Italic(bool),
    Size(Style),
    Frac,
    Binom,
    Sqrt,
    Root,
    Vec,
    Mat,
    Cases,
    Between(char, char),
    Scaled,
    Middle,
    Attach,
    Place(Place),
    Accent,
    Overline,
    Underline,
    Under(char),
    Upper(char),
    Class,
    Operator,
    Stretch,
    Cancel,
}

const TEXT: Style = Style::Sized { display: false, level: 0 };

names! {
    pub static NAMES: Named = {
    "arccos" => N("arccos", Beside), "arcsin" => N("arcsin", Beside), "arctan" => N("arctan", Beside),
    "arg" => N("arg", Beside), "cos" => N("cos", Beside), "cosh" => N("cosh", Beside), "cot" => N("cot", Beside),
    "coth" => N("coth", Beside), "csc" => N("csc", Beside), "csch" => N("csch", Beside), "ctg" => N("ctg", Beside),
    "deg" => N("deg", Beside), "det" => N("det", Movable), "dim" => N("dim", Beside), "exp" => N("exp", Beside),
    "gcd" => N("gcd", Movable), "lcm" => N("lcm", Movable), "hom" => N("hom", Beside), "id" => N("id", Beside),
    "im" => N("im", Beside), "inf" => N("inf", Movable), "ker" => N("ker", Beside), "lg" => N("lg", Beside),
    "lim" => N("lim", Movable), "liminf" => N("lim inf", Movable), "limsup" => N("lim sup", Movable),
    "ln" => N("ln", Beside), "log" => N("log", Beside), "max" => N("max", Movable), "min" => N("min", Movable),
    "mod" => N("mod", Beside), "Pr" => N("Pr", Movable), "sec" => N("sec", Beside), "sech" => N("sech", Beside),
    "sin" => N("sin", Beside), "sinc" => N("sinc", Beside), "sinh" => N("sinh", Beside), "sup" => N("sup", Movable),
    "tan" => N("tan", Beside), "tanh" => N("tanh", Beside), "tg" => N("tg", Beside), "tr" => N("tr", Beside),
    "thin" => W(room::THIN), "med" => W(0.222_222), "thick" => W(0.277_777), "quad" => W(1.0), "wide" => W(2.0),
    "dif" => Named::Differential("d"), "Dif" => Named::Differential("D"),
    "serif" => F(Function::Variant(Plain)), "sans" => F(Function::Variant(SansSerif)),
    "cal" => F(Function::Variant(Chancery)), "scr" => F(Function::Variant(Roundhand)),
    "frak" => F(Function::Variant(Fraktur)), "mono" => F(Function::Variant(Monospace)),
    "bb" => F(Function::Variant(DoubleStruck)), "bold" => F(Function::Bold), "italic" => F(Function::Italic(true)),
    "upright" => F(Function::Italic(false)),
    "display" => F(Function::Size(Style::Sized { display: true, level: 0 })), "inline" => F(Function::Size(TEXT)),
    "script" => F(Function::Size(Style::Sized { display: false, level: 1 })),
    "sscript" => F(Function::Size(Style::Sized { display: false, level: 2 })),
    "frac" => F(Function::Frac), "binom" => F(Function::Binom), "sqrt" => F(Function::Sqrt),
    "root" => F(Function::Root), "vec" => F(Function::Vec), "mat" => F(Function::Mat), "cases" => F(Function::Cases),
    "abs" => F(Function::Between('|', '|')), "norm" => F(Function::Between('‖', '‖')),
    "floor" => F(Function::Between('⌊', '⌋')), "ceil" => F(Function::Between('⌈', '⌉')),
    "round" => F(Function::Between('⌊', '⌉')), "lr" => F(Function::Scaled), "mid" => F(Function::Middle),
    "attach" => F(Function::Attach), "scripts" => F(Function::Place(Beside)), "limits" => F(Function::Place(Around)),
    "accent" => F(Function::Accent), "overline" => F(Function::Overline), "underline" => F(Function::Underline),
    "underbrace" => F(Function::Under('⏟')), "overbrace" => F(Function::Upper('⏞')),
    "underbracket" => F(Function::Under('⎵')), "overbracket" => F(Function::Upper('⎴')),
    "underparen" => F(Function::Under('⏝')), "overparen" => F(Function::Upper('⏜')),
    "undershell" => F(Function::Under('⏡')), "overshell" => F(Function::Upper('⏠')),
    "class" => F(Function::Class), "op" => F(Function::Operator), "stretch" => F(Function::Stretch),
    "cancel" => F(Function::Cancel),
    }
}

/// The accent a symbol is when it is called: the combining character, which math fonts can widen, or an arrow, which
/// they widen as it is.
pub fn accent(symbol: &str) -> Option<char> {
    Some(match symbol {
        "`" => '\u{300}',
        "´" => '\u{301}',
        "^" | "ˆ" => '\u{302}',
        "~" | "∼" | "˜" => '\u{303}',
        "¯" => '\u{304}',
        "-" | "–" | "‾" | "−" => '\u{305}',
        "˘" => '\u{306}',
        "." | "˙" | "⋅" => '\u{307}',
        "¨" => '\u{308}',
        "\u{20db}" => '\u{20db}',
        "\u{20dc}" => '\u{20dc}',
        "∘" | "○" => '\u{30a}',
        "˝" => '\u{30b}',
        "ˇ" => '\u{30c}',
        "←" => '←',
        "→" | "⟶" => '→',
        "↔" | "↔\u{fe0e}" | "⟷" => '↔',
        "↼" => '↼',
        "⇀" => '⇀',
        _ => return None,
    })
}

/// The bracket that closes one, when a symbol that opens is called.
pub fn closing(open: char) -> Option<char> {
    const PAIRS: &str = "()⟮⟯⦇⦈⦅⦆⦓⦔⦕⦖{}⦃⦄[]⦍⦐⦏⦎⟦⟧⦋⦌❲❳⟬⟭⦗⦘⟅⟆⎰⎱⧘⧙⧚⧛⟨⟩⧼⧽⦑⦒⦉⦊⟪⟫⌜⌝⌞⌟⌈⌉⌊⌋||‖‖⦀⦀⦙⦙⦚⦚";
    let mut signs = PAIRS.chars();
    while let (Some(first), Some(second)) = (signs.next(), signs.next()) {
        if first == open {
            return Some(second);
        }
    }
    None
}
