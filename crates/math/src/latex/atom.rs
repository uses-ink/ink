use codex::styling::MathStyle;
use model::Flaw;
use model::math::{Part, Place, Role, Sign, Slant, Style};
use smol_str::SmolStr;

use super::command::Command;
use super::leaf::Leaf;
use super::word::GAP;
use super::{Atom, Closing, Latex};
use crate::fence::{Fence, Frac};
use crate::letters::{self, Font};
use crate::reader::{Found, Reader as _};
use crate::room;

impl Latex<'_> {
    /// The one part a command takes: a group, a sign, or another command and what that takes.
    pub(super) fn argument(&mut self, font: Option<Font>) -> Found<Part> {
        self.skip();
        let from = self.0.at.place();
        let atom = self.deeper(|reader| match reader.0.at.byte() {
            Some(b'\\') => {
                let command = reader.command()?;
                reader.perform(command, from, font)
            }
            _ => reader.plain(font, true),
        })?;
        Ok(atom.map_or_else(|| Part::Row(Vec::new()), |atom| atom.part))
    }

    /// What is no command: a letter, a number, a sign or a group. As an argument, only one digit of a number.
    pub(super) fn plain(&mut self, font: Option<Font>, one: bool) -> Found<Option<Atom>> {
        let from = self.0.at.place();
        let Some(letter) = self.0.at.letter() else { return Err(self.wrong(from, Flaw::Missing)) };
        let part = match letter {
            '{' => {
                self.0.at.take(1);
                if one {
                    let (line, _) = self.line(font, Closing::Brace(from))?;
                    self.0.stack.one(line)
                } else {
                    self.group(Closing::Brace(from), font)?
                }
            }
            '0'..='9' => {
                let length = if one { 1 } else { self.0.at.number() };
                Part::Number(letters::styled(self.0.at.take(length), font))
            }
            '_' | '^' | '\'' if !one => Part::Row(Vec::new()),
            '}' | '&' | '_' | '^' => return Err(self.wrong(from, Flaw::Missing)),
            '#' | '$' => return Err(self.wrong(from, Flaw::Stray(letter))),
            '~' => {
                self.0.at.take(1);
                Part::Words(GAP)
            }
            _ => return Ok(Some(self.sign(letter, font))),
        };
        Ok(Some(part.into()))
    }

    /// What a command read at byte `from` makes; none when it shows nothing. What holds no other part is made apart, so
    /// that what does takes little of the stack.
    pub(super) fn perform(&mut self, command: Command, from: usize, font: Option<Font>) -> Found<Option<Atom>> {
        match self.leaf(command, from, font)? {
            Leaf::Shown(atom) => return Ok(Some(atom)),
            Leaf::Nothing => return Ok(None),
            Leaf::Holder => {}
        }
        let part = match command {
            Command::Class(role) => return self.class(role, font).map(Some),
            Command::Accent(_)
            | Command::Upper(_)
            | Command::Under(_)
            | Command::Overline
            | Command::Underline
            | Command::Reach(_) => {
                return self.cover(command, font).map(Some);
            }
            Command::Set(over) => self.set(over, font),
            Command::Fraction(frac) => self.fraction(frac, font),
            Command::Genfrac => self.genfrac(font),
            Command::Root => self.root(font),
            Command::Not => self.struck(font),
            Command::Boxed => self.styled(Style::Framed, font),
            Command::Cancel(strike) => self.styled(Style::Struck(strike), font),
            Command::Textcolor => {
                let ink = Style::Ink(self.colour()?);
                self.styled(ink, font)
            }
            Command::Substack => self.substack(),
            Command::Pmod => self.modulo(font),
            Command::Left => self.fenced(from, font),
            Command::Begin => self.begin(from, font),
            Command::Group => self.group(Closing::Group(from), font),
            Command::Font(font) => self.argument(font),
            Command::Styled(style) => self.argument(Some(Font::Fixed(style))),
            Command::Rule | Command::Row => Err(self.wrong(from, Flaw::Cell)),
            Command::Right | Command::End | Command::Ungroup => Err(self.wrong(from, Flaw::Close)),
            _ => Err(self.wrong(from, Flaw::Missing)),
        };
        Ok(Some(part?.into()))
    }

    /// Parts to what closes them, as one.
    fn group(&mut self, closing: Closing, font: Option<Font>) -> Found<Part> {
        let (line, _) = self.deeper(|reader| reader.line(font, closing))?;
        Ok(self.0.stack.one(line))
    }

    /// Two brackets as tall as what is between them, the first after a `\left` at byte `from`.
    fn fenced(&mut self, from: usize, font: Option<Font>) -> Found<Part> {
        let open = self.bracket(Role::Open)?.map(|sign| sign.text);
        let (inside, _) = self.deeper(|reader| reader.line(font, Closing::Right(from)))?;
        let close = self.bracket(Role::Close)?.map(|sign| sign.text);
        Ok(self.0.stack.fenced(inside, Fence { open, close }))
    }

    fn fraction(&mut self, frac: Frac, font: Option<Font>) -> Found<Part> {
        let over = self.argument(font)?;
        Ok(frac.part(over, self.argument(font)?))
    }

    fn styled(&mut self, style: Style, font: Option<Font>) -> Found<Part> {
        Ok(Part::Styled(style, vec![self.argument(font)?]))
    }

    fn modulo(&mut self, font: Option<Font>) -> Found<Part> {
        let sign = |text: &'static str, role| Part::Sign(Sign::new(SmolStr::new_static(text), role));
        let line = self.0.stack.line();
        self.0.stack.push(line, room::ems(1.0));
        self.0.stack.push(line, sign("(", Role::Open));
        self.0.stack.push(line, Part::Name(SmolStr::new_static("mod"), Slant::Function));
        let of = self.argument(font)?;
        self.0.stack.push(line, of);
        self.0.stack.push(line, sign(")", Role::Close));
        Ok(Part::Row(self.0.stack.list(line)))
    }

    /// The next part, as a sign with a role.
    fn class(&mut self, role: Option<Role>, font: Option<Font>) -> Found<Atom> {
        let upright = (role == Some(Role::Large)).then_some(Font::Fixed(MathStyle::Plain));
        let part = self.argument(upright.or(font))?;
        let place = if role == Some(Role::Large) { Place::Movable } else { Place::Beside };
        let part = match (part, role) {
            (Part::Name(text, _) | Part::Sign(Sign { text, .. }), Some(role)) => Part::Sign(Sign::new(text, role)),
            (part, _) => part,
        };
        Ok(Atom { part, place })
    }
}
