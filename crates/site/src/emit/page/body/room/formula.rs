use model::Formula;
use model::math::{Cell, Fraction, Part, Place, Role, Script, Sign, Slant};
use unspliced::Length;
use unspliced::css::unit;

use super::Room;

impl Room {
    /// What stands around a sign between two parts, and after a function.
    const AIR: usize = 2;
    /// How much of an em a character is, in thousandths.
    const LETTER: i64 = 500;

    /// That of a formula: its parts beside each other, each as wide as on a line of its own.
    pub fn formula(formula: &Formula) -> Self {
        Self(Self::parts(&formula.parts))
    }

    fn parts(parts: &[Part]) -> usize {
        parts.iter().map(Self::part).fold(0, usize::saturating_add)
    }

    fn part(part: &Part) -> usize {
        match part {
            Part::Name(text, Slant::Function) => Self::letters(text).saturating_add(Self::AIR),
            Part::Name(text, _) | Part::Number(text) | Part::Words(text) => Self::letters(text),
            Part::Sign(sign) => Self::sign(sign),
            Part::Space(width) => Self::space(*width),
            Part::Strut(_) => 0,
            Part::Row(parts) => Self::parts(parts),
            // A line or a frame reaches a little further than what it is drawn around.
            Part::Styled(_, parts) => Self::parts(parts).saturating_add(1),
            Part::Fraction(fraction) => {
                let Fraction { over, under, .. } = &**fraction;
                Self::part(over).max(Self::part(under)).saturating_add(1)
            }
            Part::Root { of, degree } => {
                let degree = degree.as_deref().map_or(0, Self::part);
                Self::part(of).saturating_add(degree).saturating_add(Self::AIR)
            }
            Part::Script(script) => Self::script(script),
            Part::Table(_, rows) => Self::grid(rows),
        }
    }

    /// Letters of the fonts for math and for text, of which capitals, `m` and `w` are as wide as two others.
    fn letters(text: &str) -> usize {
        let broad = text.chars().filter(|letter| letter.is_ascii_uppercase() || matches!(letter, 'm' | 'w')).count();
        Self::columns(text).saturating_add(broad)
    }

    /// A sign, which is as wide as two letters where it is one of those that are drawn large.
    fn sign(Sign { text, role, .. }: &Sign) -> usize {
        let text = text.chars().count();
        match role {
            Role::Binary | Role::Relation | Role::Large => text.saturating_add(Self::AIR),
            Role::Small | Role::Open | Role::Close | Role::Plain => text,
        }
    }

    /// Room in ems. What is typed in another unit may be as wide as anything.
    fn space(width: Length) -> usize {
        let (num, unit) = (width.dim().num().thousandths(), width.dim().unit());
        if num <= 0 {
            0
        } else if unit == unit::em {
            usize::try_from(num.unsigned_abs().div_ceil(Self::LETTER.unsigned_abs())).unwrap_or(usize::MAX)
        } else {
            usize::MAX
        }
    }

    fn script(Script { of, low, high, place }: &Script) -> usize {
        let of = Self::part(of);
        let small = |part: &Option<Part>| part.as_ref().map_or(0, Self::part);
        let around = small(low).max(small(high));
        if *place == Place::Beside { of.saturating_add(around) } else { of.max(around) }
    }

    fn grid(rows: &[Vec<Cell>]) -> usize {
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut widths = vec![0; columns];
        for row in rows {
            for (width, cell) in widths.iter_mut().zip(row) {
                *width = Self::parts(&cell.parts).max(*width);
            }
        }
        Self::beside(widths)
    }
}
