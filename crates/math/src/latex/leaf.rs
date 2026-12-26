use model::Flaw;
use model::math::{Part, Place, Role, Sign, Slant, Strut, Style};
use smol_str::SmolStr;
use unspliced::css::unit;

use super::command::Command;
use super::word::GAP;
use super::{Atom, Latex};
use crate::class::Class;
use crate::letters::{self, Font};
use crate::reader::{Found, Reader as _};
use crate::room;

/// What a command that may hold no other part makes.
pub enum Leaf {
    Shown(Atom),
    /// Nothing that shows.
    Nothing,
    /// It holds other parts, which are still to be read.
    Holder,
}

impl Latex<'_> {
    /// A letter or a sign as it is typed.
    pub(super) fn sign(&mut self, letter: char, font: Option<Font>) -> Atom {
        let text = self.0.at.cluster();
        let shown = match letter {
            '-' => "−",
            '*' => "∗",
            '\'' => "′",
            _ => text,
        };
        match Class::of(letter) {
            Class::Letter => letters::name(shown, font).into(),
            Class::Sign(role) => {
                let place = if role == Role::Large { Class::place(letter) } else { Place::Beside };
                Atom { part: Part::Sign(Sign::new(letters::plain(shown), role)), place }
            }
        }
    }

    /// What a command makes that holds no other part, if it is one of those.
    pub(super) fn leaf(&mut self, command: Command, from: usize, font: Option<Font>) -> Found<Leaf> {
        let fixed = |text: &'static str, role| Part::Sign(Sign::new(SmolStr::new_static(text), role));
        let placed = |part, place| Ok(Leaf::Shown(Atom { part, place }));
        let part = match command {
            Command::Letter(text) => letters::name(text, font),
            Command::Binary(text) => fixed(text, Role::Binary),
            Command::Relation(text) => fixed(text, Role::Relation),
            Command::Open(text) => fixed(text, Role::Open),
            Command::Close(text) => fixed(text, Role::Close),
            Command::Sign(text) | Command::Fence(text) => fixed(text, Role::Plain),
            Command::Small(text) => fixed(text, Role::Small),
            Command::Large(text) => {
                return placed(fixed(text, Role::Large), text.chars().next().map_or(Place::Movable, Class::place));
            }
            Command::Intop => return placed(fixed("∫", Role::Large), Place::Movable),
            Command::Function(name, place) => {
                return placed(Part::Name(SmolStr::new_static(name), Slant::Function), place);
            }
            Command::Operator => {
                let place = if self.0.at.eat("*") { Place::Movable } else { Place::Beside };
                return placed(Part::Name(self.words()?, Slant::Function), place);
            }
            Command::Nothing => return Ok(Leaf::Nothing),
            Command::Wide(units) if units < 0.0 => return Ok(Leaf::Nothing),
            Command::Wide(units) => room::ems(units / 18.0),
            Command::Gap => Part::Words(GAP),
            Command::Strut(tall) => Part::Strut(Box::new(Strut { height: room::length(tall, unit::em), depth: None })),
            Command::Kern => match self.length()? {
                Some(width) => Part::Space(width),
                None => return Ok(Leaf::Nothing),
            },
            Command::Box => {
                let width = self.length()?.map(Part::Space);
                let strut = Strut { height: self.length()?, depth: self.length()? };
                Part::Row(width.into_iter().chain([Part::Strut(Box::new(strut))]).collect())
            }
            Command::Dots => {
                self.skip();
                let low = matches!(self.0.at.byte(), Some(b'.' | b','));
                letters::name(if low { "…" } else { "⋯" }, None)
            }
            Command::Tall(ems) => {
                let sign = self.bracket(Role::Plain)?.ok_or_else(|| self.wrong(from, Flaw::Bracket))?;
                Part::Sign(Sign { size: room::length(ems, unit::em).map(Box::new), ..sign.stretched() })
            }
            Command::Middle => {
                let sign = self.bracket(Role::Plain)?.ok_or_else(|| self.wrong(from, Flaw::Bracket))?;
                Part::Sign(Sign { role: Role::Plain, ..sign }.stretched())
            }
            Command::Colorbox => Part::Styled(Style::Paper(self.colour()?), vec![self.text(None)?]),
            Command::Fcolorbox => {
                self.colour()?;
                Part::Styled(Style::Framed, vec![Part::Styled(Style::Paper(self.colour()?), vec![self.text(None)?])])
            }
            Command::Text(style) => self.text(style.map(Font::Fixed))?,
            _ => return Ok(Leaf::Holder),
        };
        Ok(Leaf::Shown(part.into()))
    }
}
