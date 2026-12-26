use model::Flaw;
use model::math::{Part, Place, Role, Sign, Slant};

use super::command::Command;
use super::{Atom, Latex};
use crate::letters::{Font, Scripts};
use crate::reader::{Found, Reader as _, Refusal};

impl Atom {
    /// Whether it may be said where its scripts go: only a large sign or a function has a say in that.
    fn operator(&self) -> bool {
        self.place != Place::Beside
            || matches!(self.part, Part::Sign(Sign { role: Role::Large, .. }) | Part::Name(_, Slant::Function))
    }
}

impl Latex<'_> {
    /// Whether something that belongs to the part before is next, spaces aside.
    pub(super) fn scripted(&mut self) -> bool {
        self.skip();
        match self.0.at.byte() {
            Some(b'\'' | b'_' | b'^') => true,
            Some(b'\\') => self.placed(),
            _ => false,
        }
    }

    /// Whether the next command says where scripts go.
    fn placed(&self) -> bool {
        matches!(self.0.at.second(), Some(b'l' | b'n'))
            && ["\\limits", "\\nolimits"].iter().any(|name| self.0.at.rest().starts_with(name))
    }

    /// The part with the scripts that follow it.
    pub(super) fn scripts(&mut self, atom: Atom, font: Option<Font>) -> Found<Part> {
        let operator = atom.operator();
        let mut scripts = Scripts::new(atom.part, atom.place);
        loop {
            self.skip();
            let from = self.0.at.place();
            let side = match self.0.at.byte() {
                Some(b'\'') => {
                    scripts.primes += self.0.at.run(|letter| letter == '\'').len();
                    continue;
                }
                Some(b'_') => &mut scripts.low,
                Some(b'^') => &mut scripts.high,
                Some(b'\\') if self.placed() => {
                    let Command::Place(said) = self.command()? else { return Err(self.wrong(from, Flaw::Missing)) };
                    if !operator {
                        return Err(self.wrong(from, Flaw::Limits));
                    }
                    scripts.place = said;
                    continue;
                }
                _ => break,
            };
            if side.is_some() {
                return Err(Refusal::new(from..from + 1, Flaw::Twice));
            }
            self.0.at.take(1);
            *side = Some(self.argument(font)?);
        }
        Ok(scripts.part())
    }
}
