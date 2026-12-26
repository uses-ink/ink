mod atom;
mod closing;
mod colours;
mod command;
mod cover;
mod grid;
mod leaf;
mod script;
mod signs;
mod table;
mod word;

use model::math::{Part, Place, Style};
use model::{Flaw, Problem};

use crate::letters::{self, Font};
use crate::reader::{Found, Reader, Refusal, Scan};
use crate::stack::Line;
use closing::{Closing, Stop};
use command::Command;

/// Reads `LaTeX` in one pass: every byte is looked at once or twice, and nothing it says is written again, since no
/// command defines another.
pub struct Latex<'a>(Scan<'a>);

/// A part, and where its scripts go.
struct Atom {
    part: Part,
    place: Place,
}

impl From<Part> for Atom {
    fn from(part: Part) -> Self {
        Self { part, place: Place::Beside }
    }
}

impl<'a> From<Scan<'a>> for Latex<'a> {
    fn from(scan: Scan<'a>) -> Self {
        Self(scan)
    }
}

impl<'a> Reader<'a> for Latex<'a> {
    fn scan(&mut self) -> &mut Scan<'a> {
        &mut self.0
    }

    fn all(&mut self) -> Found<Vec<Part>> {
        let (line, _) = self.line(None, Closing::End)?;
        Ok(self.0.stack.list(line))
    }
}

impl Latex<'_> {
    /// Moves past what shows nothing: spaces and comments.
    fn skip(&mut self) {
        self.0.at.blank(|rest| if rest.starts_with('%') { rest.find('\n').unwrap_or(rest.len()) } else { 0 });
    }

    /// The fault of a bracket or a command at a byte that nothing closes.
    fn opened(&self, open: usize) -> Refusal {
        let named = self.0.at.since(open).strip_prefix('\\');
        let name =
            named.map_or(0, |name| name.find(|letter: char| !letter.is_ascii_alphabetic()).unwrap_or(name.len()));
        Refusal::new(open..open + 1 + name, Flaw::Open)
    }

    /// The command that comes next, its backslash ahead.
    fn command(&mut self) -> Found<Command> {
        let from = self.0.at.place();
        self.0.at.take(1);
        let word = self.0.at.run(|letter| letter.is_ascii_alphabetic());
        let name = if word.is_empty() { self.0.at.cluster() } else { word };
        Command::named(name).ok_or_else(|| match name {
            "" => self.wrong(from, Flaw::Missing),
            _ => Refusal::of(from..self.0.at.place(), Problem::MathCommand { name: format!("\\{name}") }),
        })
    }

    /// Parts side by side, to what closes them or ends their cell.
    fn line(&mut self, font: Option<Font>, closing: Closing) -> Found<(Line, Stop)> {
        self.rest(font, closing, false)
    }

    /// The rest of a line, which may be all of it; `under` is whether it is the lower half of a fraction.
    fn rest(&mut self, mut font: Option<Font>, closing: Closing, under: bool) -> Found<(Line, Stop)> {
        let line = self.0.stack.line();
        loop {
            self.skip();
            let from = self.0.at.place();
            let Some(byte) = self.0.at.byte() else {
                return match closing.opened() {
                    None => Ok((line, Stop::Done)),
                    Some(open) => Err(self.opened(open)),
                };
            };
            if byte.is_ascii_alphabetic() && self.0.at.second().is_none_or(|next| next.is_ascii()) {
                let part = letters::name(self.0.at.take(1), font);
                let part = if self.scripted() { self.scripts(part.into(), font)? } else { part };
                self.0.stack.push(line, part);
                continue;
            }
            let command = if byte == b'\\' { Some(self.command()?) } else { None };
            if let Some(right) = closing.ended(byte, command) {
                if command.is_none() {
                    self.0.at.take(1);
                }
                return if right { Ok((line, Stop::Done)) } else { Err(self.wrong(from, Flaw::Close)) };
            }
            let cell = byte == b'&';
            if cell || matches!(command, Some(Command::Row)) {
                self.0.at.take(usize::from(cell));
                let stop = if cell { Stop::Cell } else { Stop::Row };
                return if closing.takes(stop) { Ok((line, stop)) } else { Err(self.wrong(from, Flaw::Cell)) };
            }
            let style = match command {
                Some(Command::Switch(style)) => {
                    font = Some(Font::Fixed(style));
                    continue;
                }
                Some(Command::Over(_)) if under => return Err(self.wrong(from, Flaw::Over)),
                Some(Command::Over(frac)) => {
                    let over = self.0.stack.one(line);
                    let (under, stop) = self.deeper(|reader| reader.rest(font, closing, true))?;
                    let under = self.0.stack.one(under);
                    self.0.stack.push(line, frac.part(over, under));
                    return Ok((line, stop));
                }
                Some(Command::Size(size)) => size,
                Some(Command::Color) => Style::Ink(self.colour()?),
                _ => {
                    let atom = match command {
                        Some(command) => self.perform(command, from, font)?,
                        None => self.plain(font, false)?,
                    };
                    self.add(line, atom, font)?;
                    continue;
                }
            };
            let (rest, stop) = self.deeper(|reader| reader.rest(font, closing, under))?;
            let rest = self.0.stack.list(rest);
            self.0.stack.push(line, Part::Styled(style, rest));
            return Ok((line, stop));
        }
    }

    /// Adds what was read to a line, with the scripts that follow it.
    fn add(&mut self, line: Line, atom: Option<Atom>, font: Option<Font>) -> Found<()> {
        if let Some(atom) = atom {
            let part = if self.scripted() { self.scripts(atom, font)? } else { atom.part };
            self.0.stack.push(line, part);
        }
        Ok(())
    }
}

/// Every command.
#[cfg(test)]
pub fn names() -> impl Iterator<Item = &'static str> {
    signs::SIGNS.all().chain(table::COMMANDS.all())
}

/// Every command that is one sign.
#[cfg(test)]
pub fn signs() -> impl Iterator<Item = &'static str> {
    signs::SIGNS.all()
}
