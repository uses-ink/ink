use std::ops::Range;

use model::Flaw;
use model::math::Part;
use unicode_ident::{is_xid_continue, is_xid_start};

use super::value::Value;
use super::{Typst, Until, Voice};
use crate::reader::{Found, Reader as _, Refusal};

/// What a function was given in its brackets.
pub struct Given<'a> {
    /// Its arguments with no name.
    pub parts: Vec<Part>,
    /// How many of them are before each semicolon.
    pub rows: Vec<usize>,
    pub named: Vec<(&'a str, Value)>,
    /// The bytes of the brackets.
    pub at: Range<usize>,
}

impl Given<'_> {
    pub fn wrong(&self, flaw: Flaw) -> Refusal {
        Refusal::new(self.at.clone(), flaw)
    }

    /// The arguments when there are as many as are asked for, and none with a name.
    pub fn exactly<const COUNT: usize>(self) -> Found<[Part; COUNT]> {
        if !self.named.is_empty() {
            return Err(self.wrong(Flaw::Argument));
        }
        self.parts.try_into().map_err(|_| Refusal::new(self.at, Flaw::Count(COUNT)))
    }
}

impl<'a> Typst<'a> {
    /// The arguments in the round brackets ahead, the first and the others each in their font.
    pub(super) fn given(&mut self, first: Voice, others: Voice) -> Found<Given<'a>> {
        let from = self.scan.at.place();
        self.scan.at.take(1);
        let mut given = Given { parts: Vec::new(), rows: Vec::new(), named: Vec::new(), at: from..from };
        loop {
            self.skip();
            if self.scan.at.eat(")") {
                break;
            }
            if self.scan.at.byte().is_none() {
                return Err(Refusal::open(from));
            }
            let voice = if given.parts.is_empty() { first } else { others };
            if let Some(name) = self.label() {
                let value = self.value(voice)?;
                given.named.push((name, value));
            } else {
                let line = self.sequence(voice, Until::Argument)?;
                given.parts.push(self.scan.stack.one(line));
            }
            self.skip();
            let at = self.scan.at.place();
            if self.scan.at.eat(";") {
                given.rows.push(given.parts.len());
            } else if !self.scan.at.eat(",") && self.scan.at.byte().is_some_and(|byte| byte != b')') {
                return Err(self.wrong(at, Flaw::Argument));
            }
        }
        given.at.end = self.scan.at.place();
        Ok(given)
    }

    /// The name of an argument, past its colon.
    fn label(&mut self) -> Option<&'a str> {
        let mut ahead = self.scan.at;
        ahead.take(ahead.word());
        if !matches!(ahead.byte(), Some(b':' | b'-' | b'_')) {
            return None;
        }
        ahead = self.scan.at;
        let name = ahead.run(|letter| letter == '-' || is_xid_continue(letter));
        let named = name.starts_with(is_xid_start) && ahead.byte() == Some(b':');
        if !named || ahead.rest().starts_with(":=") || ahead.rest().starts_with("::=") {
            return None;
        }
        ahead.take(1);
        self.scan.at = ahead;
        Some(name)
    }
}
