use model::math::{Part, Role, Sign, Slant};

use crate::fence::{Fence, fit};
use crate::room;

/// The parts of every line that is still being read, the innermost last, so that no line grows a list of its own.
#[derive(Default)]
pub struct Stack(Vec<Part>);

/// Parts side by side, by where they start in the stack.
#[derive(Clone, Copy)]
pub struct Line(usize);

impl Stack {
    /// A new line, inside the one before.
    pub const fn line(&self) -> Line {
        Line(self.0.len())
    }

    /// Adds the next part of a line, with the room before it that TeX leaves and a browser does not.
    pub fn push(&mut self, line: Line, part: Part) {
        match &part {
            Part::Sign(Sign { role: Role::Binary, .. }) if !self.waits(line) => {
                self.0.push(alone(part));
                return;
            }
            Part::Sign(Sign { role: Role::Relation | Role::Close | Role::Plain, .. }) => self.settle(line),
            Part::Sign(Sign { role: Role::Open, .. }) | Part::Space(_) => {}
            _ => {
                if let Some(last) = self.of(line).last()
                    && (Self::function(Self::end(last)) && !Self::opens(&part)
                        || Self::function(Self::start(&part)) && Self::operand(last))
                {
                    self.0.push(room::ems(room::THIN));
                }
            }
        }
        self.0.push(part);
    }

    fn of(&self, line: Line) -> &[Part] {
        self.0.get(line.0..).unwrap_or_default()
    }

    pub fn is_empty(&self, line: Line) -> bool {
        self.of(line).is_empty()
    }

    /// The parts of a line, with nothing more to come.
    pub fn list(&mut self, line: Line) -> Vec<Part> {
        self.settle(line);
        if line.0 == 0 { std::mem::take(&mut self.0) } else { self.0.split_off(line.0) }
    }

    /// The same as one part.
    pub fn one(&mut self, line: Line) -> Part {
        self.settle(line);
        if self.0.len() == line.0 + 1
            && let Some(only) = self.0.pop()
        {
            return only;
        }
        Part::Row(self.list(line))
    }

    /// The same between two brackets.
    pub fn fenced(&mut self, line: Line, fence: Fence) -> Part {
        if fence.open.is_none() && fence.close.is_none() {
            return self.one(line);
        }
        self.settle(line);
        let (open, close) = fence.signs();
        if let Some(open) = open {
            self.0.insert(line.0, open);
        }
        self.0.extend(close);
        let mut row = self.list(line);
        fit(&mut row);
        Part::Row(row)
    }

    /// Whether the part before, spaces aside, is one a sign can stand after.
    fn waits(&self, line: Line) -> bool {
        self.of(line).iter().rev().find(|part| !matches!(part, Part::Space(_))).is_some_and(Self::operand)
    }

    /// The first of the parts in it.
    fn start(part: &Part) -> &Part {
        if let Part::Row(parts) = part { parts.first().unwrap_or(part) } else { part }
    }

    /// The last of the parts in it.
    fn end(part: &Part) -> &Part {
        if let Part::Row(parts) = part { parts.last().unwrap_or(part) } else { part }
    }

    /// Whether it starts with a bracket, which stands close to the function it belongs to.
    fn opens(part: &Part) -> bool {
        matches!(Self::start(part), Part::Sign(Sign { role: Role::Open, .. }))
    }

    /// A sign that waits for a second part and gets none is a mark on the first: x^+.
    fn settle(&mut self, line: Line) {
        if let Some(Part::Sign(Sign { role: Role::Binary, .. })) = self.of(line).last()
            && let Some(last) = self.0.pop()
        {
            self.0.push(alone(last));
        }
    }

    /// Whether a sign after it stands between two parts.
    fn operand(part: &Part) -> bool {
        match part {
            Part::Sign(Sign { role, .. }) => *role == Role::Close,
            Part::Space(_) => false,
            part => !Self::function(Self::end(part)),
        }
    }

    fn function(part: &Part) -> bool {
        match part {
            Part::Name(_, slant) => *slant == Slant::Function,
            Part::Script(script) => Self::function(&script.of),
            _ => false,
        }
    }
}

/// A sign with no room around it: browsers leave none around a name.
pub fn alone(part: Part) -> Part {
    match part {
        Part::Sign(sign) if sign.role == Role::Binary => Part::Name(sign.text, Slant::Usual),
        part => part,
    }
}
