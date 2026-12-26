use model::Flaw;
use model::math::Part;
use smol_str::{SmolStr, SmolStrBuilder};

use super::{Typst, Until, Voice};
use crate::reader::{Found, Reader as _, Refusal};

/// What a named argument is.
pub enum Value {
    /// Math.
    Part(Part),
    /// A text, or the name of something.
    Word(SmolStr),
    /// `none`.
    Nothing,
    /// `true` or `false`.
    Flag(bool),
    /// A whole number.
    Number(isize),
}

impl Typst<'_> {
    /// The value of a named argument: math, a text, or after a `#` one word or number.
    pub(super) fn value(&mut self, voice: Voice) -> Found<Value> {
        self.skip();
        let from = self.scan.at.place();
        if self.scan.at.byte() == Some(b'"') {
            return Ok(Value::Word(self.string()?));
        }
        if !self.scan.at.eat("#") {
            let line = self.sequence(voice, Until::Argument)?;
            return Ok(Value::Part(self.scan.stack.one(line)));
        }
        if self.scan.at.byte() == Some(b'"') {
            return Ok(Value::Word(self.string()?));
        }
        let word = self.scan.at.run(|letter| letter.is_alphanumeric() || matches!(letter, '-' | '.'));
        match word {
            "none" => Ok(Value::Nothing),
            "true" => Ok(Value::Flag(true)),
            "false" => Ok(Value::Flag(false)),
            "" => Err(self.wrong(from, Flaw::Code)),
            word => Ok(word.parse().map_or_else(|_| Value::Word(SmolStr::new(word)), Value::Number)),
        }
    }

    /// A text between quotes, the first of them ahead.
    pub(super) fn string(&mut self) -> Found<SmolStr> {
        let from = self.scan.at.place();
        self.scan.at.take(1);
        let mut text = SmolStrBuilder::new();
        loop {
            text.push_str(self.scan.at.run(|letter| letter != '"' && letter != '\\'));
            if self.scan.at.eat("\"") {
                return Ok(text.finish());
            }
            if !self.scan.at.eat("\\") {
                return Err(Refusal::open(from));
            }
            let coded = self.scan.at.byte() == Some(b'u');
            text.push(match self.escaped()? {
                'n' | 't' | 'r' if !coded => ' ',
                other => other,
            });
        }
    }

    /// The letter after a backslash.
    pub(super) fn escaped(&mut self) -> Found<char> {
        let from = self.scan.at.place();
        if self.scan.at.eat("u{") {
            let code = self.scan.at.run(|letter| letter.is_ascii_hexdigit());
            let letter =
                u32::from_str_radix(code, 16).ok().and_then(char::from_u32).filter(|letter| !letter.is_control());
            return letter.filter(|_| self.scan.at.eat("}")).ok_or_else(|| self.wrong(from, Flaw::Missing));
        }
        let letter = self.scan.at.letter().ok_or_else(|| self.wrong(from, Flaw::Missing))?;
        self.scan.at.take(letter.len_utf8());
        Ok(letter)
    }
}
