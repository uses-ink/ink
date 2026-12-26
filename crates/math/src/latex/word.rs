use model::Flaw;
use model::math::Part;
use smol_str::{SmolStr, SmolStrBuilder};
use unspliced::Length;
use unspliced::css::{Color, unit};

use super::closing::Closing;
use super::{Latex, colours};
use crate::letters::{self, Font};
use crate::reader::{Found, Reader as _, Refusal};
use crate::room;

/// The space between two words, which browsers keep at the ends of a text only when it does not break.
pub const GAP: SmolStr = SmolStr::new_static("\u{a0}");

/// The most of any unit a length may have, as in TeX.
const LONGEST: f64 = 16383.0;
/// A point of TeX, a little less than one of CSS, which TeX calls a big point.
const POINT: f64 = 72.0 / 72.27;
/// The point of Didot.
const DIDOT: f64 = POINT * 1238.0 / 1157.0;

impl<'a> Latex<'a> {
    /// The text between the next brackets, as it is typed, and its first byte.
    pub(super) fn raw(&mut self) -> Found<(&'a str, usize)> {
        self.skip();
        let from = self.0.at.place();
        if self.0.at.byte() != Some(b'{') {
            let one = self.0.at.cluster();
            return if one.is_empty() || one == "\\" { Err(self.wrong(from, Flaw::Missing)) } else { Ok((one, from)) };
        }
        self.0.at.take(1);
        let (mut open, mut escaped) = (1_usize, false);
        let end = self.0.at.rest().bytes().position(|byte| {
            match byte {
                b'{' if !escaped => open += 1,
                b'}' if !escaped => open -= 1,
                _ => {}
            }
            escaped = byte == b'\\' && !escaped;
            open == 0
        });
        let Some(end) = end else { return Err(Refusal::open(from)) };
        let inside = self.0.at.take(end);
        self.0.at.take(1);
        Ok((inside, from + 1))
    }

    /// The words between the next brackets, where a backslash keeps a sign as it is.
    pub(super) fn words(&mut self) -> Found<SmolStr> {
        let (text, from) = self.raw()?;
        Self::said(text, from)
    }

    /// What words typed from a byte on say.
    fn said(text: &str, from: usize) -> Found<SmolStr> {
        let edge = |text: &str| text.starts_with(char::is_whitespace);
        let inside = text.trim();
        let mut words = SmolStrBuilder::new();
        if edge(text) {
            words.push_str(&GAP);
        }
        let mut letters = inside.char_indices();
        while let Some((_, letter)) = letters.next() {
            match letter {
                '\\' => match letters.next() {
                    Some((_, ' ')) => words.push_str(&GAP),
                    Some((_, sign)) if sign.is_ascii_punctuation() => words.push(sign),
                    _ => return Err(Refusal::new(from..from + text.len(), Flaw::Words)),
                },
                '~' => words.push_str(&GAP),
                '{' | '}' => {}
                '$' => return Err(Refusal::new(from..from + text.len(), Flaw::Words)),
                letter => words.push(letter),
            }
        }
        if !inside.is_empty() && text.ends_with(char::is_whitespace) {
            words.push_str(&GAP);
        }
        Ok(words.finish())
    }

    /// The same as a part, in a font, with the math between dollars among them.
    pub(super) fn text(&mut self, font: Option<Font>) -> Found<Part> {
        let mut inside = self.0.at;
        let (text, from) = self.raw()?;
        let after = self.0.at;
        let words = |text: &str, from| Ok(Part::Words(letters::styled(&Self::said(text, from)?, font)));
        let Some(first) = dollar(text) else { return words(text, from) };
        inside.take(from - inside.place());
        self.0.at = inside;
        let end = from + text.len();
        let mut parts = Vec::new();
        let mut next = Some(first);
        while let Some(length) = next {
            let at = self.0.at.place();
            if length > 0 {
                parts.push(words(self.0.at.take(length), at)?);
            }
            let open = self.0.at.place();
            self.0.at.take(1);
            let (line, _) = self.deeper(|reader| reader.line(None, Closing::Dollar(open)))?;
            parts.push(self.0.stack.one(line));
            // A comment in the math may have hidden the end of the words.
            let left = end.checked_sub(self.0.at.place()).ok_or_else(|| Refusal::open(open))?;
            let rest = self.0.at.rest().get(..left).unwrap_or_default();
            next = dollar(rest);
            if next.is_none() && !rest.is_empty() {
                parts.push(words(rest, self.0.at.place())?);
            }
        }
        self.0.at = after;
        Ok(Part::from_iter(parts))
    }

    pub(super) fn colour(&mut self) -> Found<Color> {
        let (name, from) = self.raw()?;
        colours::named(name).ok_or_else(|| Refusal::new(from..from + name.len().max(1), Flaw::Colour))
    }

    /// The length that comes next, in brackets or not; nothing when it is less than none.
    pub(super) fn length(&mut self) -> Found<Option<Length>> {
        self.skip();
        let from = self.0.at.place();
        let braced = self.0.at.eat("{");
        self.skip();
        let number = self.0.at.run(|letter| letter.is_ascii_digit() || matches!(letter, '.' | '-' | '+'));
        self.skip();
        let unit = self.0.at.rest().get(..2).filter(|unit| unit.bytes().all(|letter| letter.is_ascii_alphabetic()));
        let unit = self.0.at.take(unit.map_or(0, str::len));
        let measured = match unit {
            "em" => Some((1.0, unit::em)),
            "mu" => Some((1.0 / 18.0, unit::em)),
            "ex" => Some((1.0, unit::ex)),
            "pt" => Some((POINT, unit::pt)),
            "pc" => Some((12.0 * POINT, unit::pt)),
            "in" => Some((1.0, unit::r#in)),
            "bp" => Some((1.0, unit::pt)),
            "cm" => Some((1.0, unit::cm)),
            "mm" => Some((1.0, unit::mm)),
            "dd" => Some((DIDOT, unit::pt)),
            "cc" => Some((12.0 * DIDOT, unit::pt)),
            "sp" => Some((POINT / 65536.0, unit::pt)),
            _ => {
                // The whole word is what is wrong.
                self.0.at.run(|letter| letter.is_ascii_alphabetic());
                None
            }
        };
        self.skip();
        let closed = !braced || self.0.at.eat("}");
        let number = number.parse::<f64>().ok().filter(|number| closed && number.abs() <= LONGEST);
        let length = number.zip(measured);
        let Some((number, (share, unit))) = length else { return Err(self.wrong(from, Flaw::Length)) };
        Ok(room::length(number * share, unit))
    }
}

/// Where the first dollar is that no backslash keeps as it is.
fn dollar(text: &str) -> Option<usize> {
    let mut escaped = false;
    text.bytes().position(|byte| {
        let found = byte == b'$' && !escaped;
        escaped = byte == b'\\' && !escaped;
        found
    })
}
