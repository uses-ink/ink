use model::Flaw;
use model::math::{Part, Place, Role, Sign, Style};
use smol_str::SmolStr;

use super::command::Command;
use super::{Atom, Closing, Latex};
use crate::class::Class;
use crate::fence::Frac;
use crate::letters::{self, Font, wide};
use crate::reader::{Found, Reader as _};

impl Latex<'_> {
    /// The next part, with what a command puts over or under it.
    pub(super) fn cover(&mut self, command: Command, font: Option<Font>) -> Found<Atom> {
        let sign = |sign: char| Sign::new(SmolStr::from_iter([sign]), Role::Plain);
        let (low, high) = match command {
            Command::Accent(accent) => (None, Some(sign(accent))),
            Command::Upper(over) => (None, Some(sign(wide(over)).stretched())),
            Command::Under(under) => (Some(sign(wide(under)).stretched()), None),
            Command::Reach(arrow) => {
                self.skip();
                let from = self.0.at.place();
                let low = if self.0.at.eat("[") {
                    let (line, _) = self.deeper(|reader| reader.line(font, Closing::Bracket(from)))?;
                    Some(self.0.stack.one(line))
                } else {
                    None
                };
                let high = Some(self.argument(font)?);
                let of = Part::Sign(Sign::new(SmolStr::new_static(arrow), Role::Relation).stretched());
                return Ok(letters::scripts(of, low, high, Place::Around).into());
            }
            Command::Underline => return Ok(Part::Styled(Style::Underlined, vec![self.argument(font)?]).into()),
            _ => return Ok(Part::Styled(Style::Overlined, vec![self.argument(font)?]).into()),
        };
        let of = self.argument(font)?;
        let part = letters::scripts(of, low.map(Part::Sign), high.map(Part::Sign), Place::Around);
        let place = if matches!(command, Command::Accent(_)) { Place::Beside } else { Place::Around };
        Ok(Atom { part, place })
    }

    /// The second part, with the first over or under it.
    pub(super) fn set(&mut self, over: bool, font: Option<Font>) -> Found<Part> {
        let script = Some(self.argument(font)?);
        let of = self.argument(font)?;
        let (low, high) = if over { (None, script) } else { (script, None) };
        Ok(letters::scripts(of, low, high, Place::Around))
    }

    pub(super) fn root(&mut self, font: Option<Font>) -> Found<Part> {
        self.skip();
        let from = self.0.at.place();
        let degree = if self.0.at.eat("[") {
            let (line, _) = self.deeper(|reader| reader.line(font, Closing::Bracket(from)))?;
            Some(Box::new(self.0.stack.one(line)))
        } else {
            None
        };
        Ok(Part::Root { of: Box::new(self.argument(font)?), degree })
    }

    /// The next sign, with a stroke through it.
    pub(super) fn struck(&mut self, font: Option<Font>) -> Found<Part> {
        self.skip();
        let from = self.0.at.place();
        let stroke = |text: &SmolStr| -> SmolStr { text.chars().chain(['\u{338}']).collect() };
        match self.argument(font)? {
            Part::Name(text, slant) => Ok(Part::Name(stroke(&text), slant)),
            Part::Number(text) => Ok(Part::Number(stroke(&text))),
            Part::Sign(sign) => Ok(Part::Sign(Sign { text: stroke(&sign.text), ..sign })),
            _ => Err(self.wrong(from, Flaw::Stroke)),
        }
    }

    /// The bracket that comes next; none for a dot.
    pub(super) fn bracket(&mut self, bar: Role) -> Found<Option<Sign>> {
        self.skip();
        let from = self.0.at.place();
        let sign = |text: &'static str, role| Some(Sign::new(SmolStr::new_static(text), role));
        let found = match self.0.at.byte() {
            Some(b'\\') => match self.command()? {
                Command::Open(text) => sign(text, Role::Open),
                Command::Close(text) => sign(text, Role::Close),
                Command::Fence(text) | Command::Relation(text @ ("↑" | "⇑" | "↓" | "⇓" | "↕" | "⇕")) => {
                    sign(text, bar)
                }
                _ => None,
            },
            Some(b'.') => {
                self.0.at.take(1);
                return Ok(None);
            }
            Some(b'<') => sign("⟨", Role::Open).inspect(|_| _ = self.0.at.take(1)),
            Some(b'>') => sign("⟩", Role::Close).inspect(|_| _ = self.0.at.take(1)),
            Some(b'/') => sign("/", bar).inspect(|_| _ = self.0.at.take(1)),
            Some(b'|') => sign("|", bar).inspect(|_| _ = self.0.at.take(1)),
            _ => self.0.at.letter().and_then(|letter| match Class::of(letter) {
                Class::Sign(role @ (Role::Open | Role::Close)) if letter != '{' && letter != '}' => {
                    Some(Sign::new(self.0.at.cluster(), role))
                }
                _ => None,
            }),
        };
        found.map(Some).ok_or_else(|| self.wrong(from, Flaw::Bracket))
    }

    /// `\genfrac` and the four things it takes before its two parts.
    pub(super) fn genfrac(&mut self, font: Option<Font>) -> Found<Part> {
        let open = self.held()?;
        let close = self.held()?;
        self.skip();
        let mut bare = self.0.at;
        let bar = if bare.eat("{}") {
            self.0.at = bare;
            None
        } else {
            self.length()?
        };
        let (size, from) = self.raw()?;
        let size = match size.trim() {
            "" => None,
            "0" => Some(Style::Sized { display: true, level: 0 }),
            "1" => Some(Style::Sized { display: false, level: 0 }),
            "2" => Some(Style::Sized { display: false, level: 1 }),
            "3" => Some(Style::Sized { display: false, level: 2 }),
            _ => return Err(self.wrong(from, Flaw::Argument)),
        };
        let frac = Frac { open, close, bar, size };
        Ok(frac.part(self.argument(font)?, self.argument(font)?))
    }

    /// A bracket between brackets, or nothing between them.
    fn held(&mut self) -> Found<Option<char>> {
        self.skip();
        let from = self.0.at.place();
        if self.0.at.byte() != Some(b'{') {
            return Ok(self.bracket(Role::Plain)?.and_then(|sign| sign.text.chars().next()));
        }
        self.0.at.take(1);
        self.skip();
        let sign = if self.0.at.byte() == Some(b'}') { None } else { self.bracket(Role::Plain)? };
        self.skip();
        if self.0.at.eat("}") {
            Ok(sign.and_then(|sign| sign.text.chars().next()))
        } else {
            Err(self.wrong(from, Flaw::Bracket))
        }
    }
}
