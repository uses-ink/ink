use model::Flaw;
use model::math::{Part, Place, Role, Sign, Slant, Strike, Style};
use smol_str::SmolStr;

use super::given::Given;
use super::table::{Function, accent};
use super::value::Value;
use super::{Held, Piece};
use crate::fence::{Fence, Frac, fit};
use crate::letters::{self, wide};
use crate::reader::Found;

impl Given<'_> {
    /// What a function makes of what it was given.
    pub fn apply(self, function: Function) -> Found<Piece> {
        let sign = |sign: char| Some(Part::Sign(Sign::new(one(wide(sign)), Role::Plain).stretched()));
        let part = match function {
            Function::Vec | Function::Mat | Function::Cases => self.matrix(function)?,
            Function::Attach => self.attached()?,
            Function::Operator => return self.operator(),
            Function::Variant(_) | Function::Bold | Function::Italic(_) => {
                let [of] = self.exactly()?;
                of
            }
            Function::Size(size) => Part::Styled(size, self.exactly::<1>()?.into()),
            Function::Cancel => self.cancelled()?,
            Function::Overline => Part::Styled(Style::Overlined, self.exactly::<1>()?.into()),
            Function::Underline => Part::Styled(Style::Underlined, self.exactly::<1>()?.into()),
            Function::Sqrt => {
                let [of] = self.exactly()?;
                Part::Root { of: Box::new(of), degree: None }
            }
            Function::Root => {
                if self.parts.len() == 1 {
                    let [of] = self.exactly()?;
                    Part::Root { of: Box::new(of), degree: None }
                } else {
                    let [degree, of] = self.exactly()?;
                    Part::Root { of: Box::new(of), degree: Some(Box::new(degree)) }
                }
            }
            Function::Frac | Function::Binom => {
                let [over, under] = self.exactly()?;
                (if matches!(function, Function::Frac) { Frac::PLAIN } else { Frac::BINOM }).part(over, under)
            }
            Function::Between(open, close) => Fence::new(one(open), one(close)).around(self.exactly::<1>()?.into()),
            Function::Scaled => {
                let [of] = self.exactly()?;
                scaled(of)
            }
            Function::Middle | Function::Stretch => {
                let wrong = self.wrong(Flaw::Argument);
                match self.exactly::<1>()? {
                    [Part::Sign(sign)] => Part::Sign(sign.stretched()),
                    _ => return Err(wrong),
                }
            }
            Function::Accent => {
                let wrong = self.wrong(Flaw::Argument);
                let [of, sign] = self.exactly()?;
                let named = match &sign {
                    Part::Sign(Sign { text, .. }) | Part::Name(text, _) => accent(text),
                    _ => None,
                };
                accented(of, named.ok_or(wrong)?)
            }
            Function::Under(under) => {
                let (of, note) = self.noted()?;
                letters::scripts(letters::scripts(of, sign(under), None, Place::Around), note, None, Place::Around)
            }
            Function::Upper(over) => {
                let (of, note) = self.noted()?;
                letters::scripts(letters::scripts(of, None, sign(over), Place::Around), None, note, Place::Around)
            }
            Function::Place(place) => {
                let [of] = self.exactly()?;
                return Ok(Piece { held: Held::Part(of), place });
            }
            Function::Class => return self.class(),
        };
        Ok(part.into())
    }

    /// One part, and what is written over or under its brace.
    fn noted(self) -> Found<(Part, Option<Part>)> {
        if self.parts.len() == 1 {
            return self.exactly().map(|[of]| (of, None));
        }
        self.exactly().map(|[of, note]| (of, Some(note)))
    }

    /// A part that is struck out, upward unless it says otherwise.
    fn cancelled(mut self) -> Found<Part> {
        let mut strike = Strike::Up;
        for (name, value) in std::mem::take(&mut self.named) {
            strike = match (name, value, strike) {
                ("cross", Value::Flag(true), _) => Strike::Cross,
                ("inverted", Value::Flag(true), Strike::Up) => Strike::Down,
                ("cross" | "inverted", Value::Flag(_), strike) => strike,
                _ => return Err(self.wrong(Flaw::Argument)),
            };
        }
        Ok(Part::Styled(Style::Struck(strike), self.exactly::<1>()?.into()))
    }

    fn operator(self) -> Found<Piece> {
        let wrong = self.wrong(Flaw::Argument);
        let place = match &self.named[..] {
            [] | [("limits", Value::Flag(false))] => Place::Beside,
            [("limits", Value::Flag(true))] => Place::Movable,
            _ => return Err(wrong),
        };
        let [of] = Given { named: Vec::new(), ..self }.exactly()?;
        let part = match of {
            Part::Words(text) | Part::Name(text, _) => Part::Name(text, Slant::Function),
            Part::Sign(sign) => Part::Sign(Sign { role: Role::Large, ..sign }),
            other => other,
        };
        Ok(Piece { held: Held::Part(part), place })
    }

    fn class(self) -> Found<Piece> {
        let wrong = self.wrong(Flaw::Argument);
        let [class, of] = self.exactly()?;
        let role = match &class {
            Part::Words(name) => match name.as_str() {
                "binary" | "vary" => Some(Role::Binary),
                "relation" => Some(Role::Relation),
                "large" => Some(Role::Large),
                "opening" => Some(Role::Open),
                "closing" => Some(Role::Close),
                "fence" | "punctuation" | "normal" | "unary" => Some(Role::Plain),
                _ => None,
            },
            _ => None,
        };
        let role = role.ok_or(wrong)?;
        let place = match role {
            Role::Large => Place::Movable,
            Role::Relation => Place::Around,
            _ => Place::Beside,
        };
        let part = match of {
            Part::Sign(Sign { text, .. }) | Part::Name(text, _) => Part::Sign(Sign::new(text, role)),
            other => other,
        };
        Ok(Piece { held: Held::Part(part), place })
    }

    fn attached(mut self) -> Found<Part> {
        let wrong = self.wrong(Flaw::Argument);
        let (mut over, mut under, mut low, mut high) = (None, None, None, None);
        for (name, value) in std::mem::take(&mut self.named) {
            let (Value::Part(part), Some(side)) = (
                value,
                match name {
                    "t" => Some(&mut over),
                    "b" => Some(&mut under),
                    "tr" => Some(&mut high),
                    "br" => Some(&mut low),
                    _ => None,
                },
            ) else {
                return Err(wrong);
            };
            *side = Some(part);
        }
        let [of] = self.exactly()?;
        Ok(letters::scripts(letters::scripts(of, low, high, Place::Beside), under, over, Place::Around))
    }
}

/// A part under an accent.
pub fn accented(of: Part, accent: char) -> Part {
    if accent == '\u{305}' {
        return Part::Styled(Style::Overlined, vec![of]);
    }
    let sign = Sign::new(one(accent), Role::Plain);
    let sign = if matches!(of, Part::Name(..)) { sign } else { sign.stretched() };
    letters::scripts(of, None, Some(Part::Sign(sign)), Place::Around)
}

/// A sign as text.
pub fn one(sign: char) -> SmolStr {
    SmolStr::from_iter([sign])
}

/// The first and the last bracket of a row, as tall as what is between them.
fn scaled(part: Part) -> Part {
    let Part::Row(mut parts) = part else { return part };
    let last = parts.len().saturating_sub(1);
    for at in [0, last] {
        if let Some(Part::Sign(sign)) = parts.get_mut(at) {
            sign.stretchy = true;
        }
    }
    fit(&mut parts);
    Part::Row(parts)
}
