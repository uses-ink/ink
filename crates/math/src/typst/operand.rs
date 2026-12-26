use model::Flaw;
use model::math::{Part, Place, Role, Sign};
use smol_str::SmolStr;

use super::expression::SCRIPT;
use super::{Held, Piece, Typst, Until, Voice};
use crate::class::Class;
use crate::fence::Fence;
use crate::letters::{self, Font};
use crate::reader::{Found, Reader as _};

/// The sign typed as several, and how long those are; the longest of those that begin alike.
fn shorthand(rest: &str) -> Option<(usize, &'static str)> {
    let signs: &[(&str, &str)] = match rest.as_bytes().first()? {
        b'-' => &[("->>", "↠"), ("-->", "⟶"), ("->", "→"), ("-", "−")],
        b':' => &[("::=", "⩴"), (":=", "≔")],
        b'!' => &[("!=", "≠")],
        b'.' => &[("...", "…")],
        b'<' => &[
            ("<==>", "⟺"),
            ("<-->", "⟷"),
            ("<--", "⟵"),
            ("<-<", "↢"),
            ("<->", "↔"),
            ("<<-", "↞"),
            ("<<<", "⋘"),
            ("<=>", "⇔"),
            ("<==", "⟸"),
            ("<~~", "⬳"),
            ("<=", "≤"),
            ("<<", "≪"),
            ("<-", "←"),
            ("<~", "⇜"),
        ],
        b'>' => &[(">->", "↣"), (">>>", "⋙"), (">=", "≥"), (">>", "≫")],
        b'=' => &[("==>", "⟹"), ("=>", "⇒"), ("=:", "≕")],
        b'|' => &[("|->", "↦"), ("|=>", "⤇"), ("||", "‖")],
        b'~' => &[("~~>", "⟿"), ("~>", "⇝"), ("~", "∼")],
        b'*' => &[("*", "∗")],
        _ => return None,
    };
    signs.iter().find(|(typed, _)| rest.starts_with(typed)).map(|(typed, sign)| (typed.len(), *sign))
}

impl Typst<'_> {
    /// Whether a closing bracket is ahead.
    pub(super) fn closes(&self) -> bool {
        self.scan.at.byte().is_some_and(|byte| match byte {
            b')' | b']' | b'}' => true,
            byte => !byte.is_ascii() && self.scan.at.letter().map(Class::of) == Some(Class::Sign(Role::Close)),
        })
    }

    pub(super) fn opens(&self) -> bool {
        self.scan.at.byte().is_some_and(|byte| match byte {
            b'(' | b'[' | b'{' => true,
            byte => !byte.is_ascii() && self.scan.at.letter().map(Class::of) == Some(Class::Sign(Role::Open)),
        })
    }

    /// One part with nothing around it, and whether brackets right after it belong to it.
    pub(super) fn operand(&mut self, least: u8, voice: Voice) -> Found<(Piece, bool)> {
        let from = self.scan.at.place();
        let Some(letter) = self.scan.at.letter() else { return Err(self.wrong(from, Flaw::Missing)) };
        let ends = |next: u8| next.is_ascii() && !next.is_ascii_alphanumeric();
        if letter.is_ascii_alphabetic() && self.scan.at.second().is_none_or(ends) {
            return Ok((letters::name(self.scan.at.take(1), voice).into(), true));
        }
        match letter {
            '#' => return Err(self.wrong(from, Flaw::Code)),
            '$' => return Err(self.wrong(from, Flaw::Stray('$'))),
            '^' | '_' | '/' | '&' => return Err(self.wrong(from, Flaw::Missing)),
            '"' => {
                let text = self.string()?;
                let number = text.starts_with(|letter: char| letter.is_ascii_digit())
                    && text.chars().all(|letter| letter.is_ascii_digit() || letter == '.');
                let shown = letters::styled(&text, voice.map(Font::upright));
                return Ok((if number { Part::Number(shown) } else { Part::Words(shown) }.into(), true));
            }
            '\\' => {
                self.scan.at.take(1);
                let text = SmolStr::from_iter([self.escaped()?]);
                return Ok((Self::symbol(&text, voice), true));
            }
            '\'' => {
                let primes = self.scan.at.run(|letter| letter == '\'').len();
                return Ok((letters::primes(primes).into(), true));
            }
            '√' | '∛' | '∜' => {
                self.scan.at.take(letter.len_utf8());
                self.skip();
                let of = Box::new(self.expression(SCRIPT, voice, "")?.bare());
                let degree = match letter {
                    '∛' => Some("3"),
                    '∜' => Some("4"),
                    _ => None,
                };
                let degree = degree.map(|degree| Box::new(Part::Number(SmolStr::new_static(degree))));
                return Ok((Part::Root { of, degree }.into(), false));
            }
            '0'..='9' => {
                let length = self.scan.at.number();
                return Ok((Part::Number(letters::styled(self.scan.at.take(length), voice)).into(), false));
            }
            _ => {}
        }
        if let Some((length, sign)) = shorthand(self.scan.at.rest()) {
            self.scan.at.take(length);
            return Ok((Self::symbol(sign, voice), false));
        }
        if self.opens() {
            return Ok((self.delimited(voice)?, false));
        }
        if unicode_ident::is_xid_start(letter) {
            let mut end = self.scan.at;
            let first = end.cluster().len();
            if self.scan.at.word() > first {
                return self.named(least, voice);
            }
        }
        let text = self.scan.at.cluster();
        let alone = Class::of(letter) == Class::Letter && letter.is_alphabetic();
        Ok((Self::symbol(text, voice), alone))
    }

    /// Parts between two brackets, the first of them ahead; one that nothing closes is a sign.
    pub(super) fn delimited(&mut self, voice: Voice) -> Found<Piece> {
        let bracket = |reader: &mut Self, double: &str, shown: &'static str| {
            if reader.scan.at.eat(double) {
                SmolStr::new_static(shown)
            } else {
                letters::plain(reader.scan.at.cluster())
            }
        };
        let open = bracket(self, "[|", "⟦");
        let line = self.sequence(voice, Until::Bracket)?;
        if self.scan.at.byte().is_none() {
            let mut parts = self.scan.stack.list(line);
            parts.insert(0, Part::Sign(Sign::new(open, Role::Open)));
            return Ok(Part::Row(parts).into());
        }
        let close = bracket(self, "|]", "⟧");
        if open == "(" && close == ")" {
            return Ok(Piece { held: Held::Round(self.scan.stack.list(line)), place: Place::Beside });
        }
        Ok(self.scan.stack.fenced(line, Fence::new(open, close)).into())
    }

    /// A symbol, as its class has it.
    pub(super) fn symbol(text: &str, voice: Voice) -> Piece {
        let first = text.chars().next().unwrap_or_default();
        match Class::of(first) {
            Class::Letter => letters::name(text, voice).into(),
            Class::Sign(role) => {
                let place = match role {
                    Role::Large => Class::place(first),
                    Role::Relation => Place::Around,
                    _ => Place::Beside,
                };
                Piece { held: Held::Part(Part::Sign(Sign::new(letters::plain(text), role))), place }
            }
        }
    }
}
