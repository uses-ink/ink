use codex::styling::{MathStyle, MathVariant, to_style};
use model::math::{Part, Place, Script, Slant};
use smol_str::SmolStr;

use crate::stack::alone;

/// How letters are shown, which Unicode has as characters of their own: `MathML` has no other way to say them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Font {
    /// One font for every letter.
    Fixed(MathStyle),
    /// What is chosen for each letter by these.
    Chosen {
        /// The family.
        variant: Option<MathVariant>,
        /// Whether it is bold.
        bold: bool,
        /// Whether it leans, when that was said.
        italic: Option<bool>,
    },
}

impl Font {
    /// The font for words, which lean only when that was said.
    pub fn upright(self) -> Self {
        match self {
            Self::Fixed(_) => self,
            Self::Chosen { variant, bold, italic } => {
                Self::Chosen { variant, bold, italic: Some(italic.unwrap_or_default()) }
            }
        }
    }

    fn style(self, letter: char) -> MathStyle {
        match self {
            Self::Fixed(style) => style,
            Self::Chosen { variant, bold, italic } => MathStyle::select(letter, variant, bold, italic),
        }
    }

    fn text(self, text: &str) -> SmolStr {
        let mut letters = text.chars();
        if let (Some(letter), None) = (letters.next(), letters.next()) {
            let mut styled = to_style(letter, self.style(letter));
            if let (Some(only), None) = (styled.next(), styled.next()) {
                return SmolStr::new_inline(only.encode_utf8(&mut [0; 4]));
            }
        }
        text.chars().flat_map(|letter| to_style(letter, self.style(letter))).collect()
    }
}

/// A text as it is, which for one letter or sign of ASCII is not copied.
pub fn plain(text: &str) -> SmolStr {
    const ASCII: &str =
        " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";
    if let [byte] = text.as_bytes()
        && let Some(at) = byte.checked_sub(b' ').map(usize::from)
        && let Some(sign) = ASCII.get(at..=at)
    {
        return SmolStr::new_static(sign);
    }
    SmolStr::new(text)
}

/// Text in a font, or as it is.
pub fn styled(text: &str, font: Option<Font>) -> SmolStr {
    font.map_or_else(|| plain(text), |font| font.text(text))
}

/// One letter as a name. As TeX and Typst have it, capital Greek stands upright and all other letters lean.
pub fn name(text: &str, font: Option<Font>) -> Part {
    let upright = |text: &str| text.chars().next().is_some_and(char::is_alphabetic);
    let Some(font) = font else {
        let greek = text.chars().next().is_some_and(|letter| matches!(letter, 'Α'..='Ω'));
        return Part::Name(plain(text), if greek { Slant::Upright } else { Slant::Usual });
    };
    let shown = font.text(text);
    let slant = if shown == text && upright(text) { Slant::Upright } else { Slant::Usual };
    Part::Name(shown, slant)
}

/// The accent that math fonts can make as wide as what is under it: they have wide forms of the combining
/// characters only.
pub const fn wide(accent: char) -> char {
    match accent {
        '^' => '\u{302}',
        '~' => '\u{303}',
        'ˇ' => '\u{30c}',
        '_' => '\u{332}',
        other => other,
    }
}

/// So many primes, as one name.
pub fn primes(count: usize) -> Part {
    let text = match count {
        1 => SmolStr::new_static("′"),
        2 => SmolStr::new_static("″"),
        3 => SmolStr::new_static("‴"),
        4 => SmolStr::new_static("⁗"),
        more => std::iter::repeat_n('′', more).collect(),
    };
    Part::Name(text, Slant::Usual)
}

/// A part with small ones around it.
pub struct Scripts {
    pub of: Part,
    pub low: Option<Part>,
    pub high: Option<Part>,
    /// How many primes it has.
    pub primes: usize,
    pub place: Place,
}

impl Scripts {
    pub const fn new(of: Part, place: Place) -> Self {
        Self { of, low: None, high: None, primes: 0, place }
    }

    /// All of it as one part. Primes stand beside what they belong to and not above it: fonts have them raised already,
    /// and Chromium would raise them again.
    pub fn part(self) -> Part {
        let Self { of, low, high, primes: count, place } = self;
        if count == 0 {
            return scripts(of, low, high, place);
        }
        if high.is_none() {
            return Part::Row(vec![scripts(of, low, None, place), primes(count)]);
        }
        scripts(Part::Row(vec![of, primes(count)]), low, high, place)
    }
}

/// A part with one below and one above it, or as it is when it has none.
pub fn scripts(of: Part, low: Option<Part>, high: Option<Part>, place: Place) -> Part {
    let (low, high) = (low.map(alone), high.map(alone));
    if low.is_none() && high.is_none() { of } else { Part::Script(Box::new(Script { of, low, high, place })) }
}
