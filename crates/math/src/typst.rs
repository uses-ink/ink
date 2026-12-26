mod blank;
mod call;
mod expression;
mod function;
mod given;
mod matrix;
mod operand;
mod table;
mod value;

use model::math::{Cell, Grid, Lines, Part, Place};
use model::{Align, Problem};

use crate::fence::Fence;
use crate::letters::{self, Font};
use crate::reader::{Found, Reader, Refusal, Scan};
use crate::room;
use crate::stack::Line;

/// Reads the math of Typst in one pass, by the rules of its own parser, without its code: what a `#` starts is
/// refused, save for the plain words and numbers some functions take.
pub struct Typst<'a> {
    scan: Scan<'a>,
    /// How many operators hold what was read so far, one around the other: `a/b/c` nests without a bracket.
    held: usize,
    /// How many may.
    most: usize,
}

type Voice = Option<Font>;

/// What ends a sequence, which stays ahead.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Until {
    /// The end of the formula.
    End,
    /// A closing bracket, whichever it is.
    Bracket,
    /// A comma, a semicolon or a closing round bracket.
    Argument,
}

/// A part that was read, and what the parts beside it need to know.
struct Piece {
    held: Held,
    place: Place,
}

enum Held {
    Part(Part),
    /// Parts in round brackets, which a fraction, a root or a script takes off.
    Round(Vec<Part>),
}

impl From<Part> for Piece {
    fn from(part: Part) -> Self {
        Self { held: Held::Part(part), place: Place::Beside }
    }
}

impl Piece {
    fn part(self) -> Part {
        match self.held {
            Held::Part(part) => part,
            Held::Round(parts) => Fence::new("(", ")").around(parts),
        }
    }

    /// The same without the round brackets around it.
    fn bare(self) -> Part {
        match self.held {
            Held::Part(part) => part,
            Held::Round(parts) => Part::from_iter(parts),
        }
    }
}

impl<'a> From<Scan<'a>> for Typst<'a> {
    fn from(scan: Scan<'a>) -> Self {
        Self { held: 0, most: scan.depth, scan }
    }
}

impl<'a> Reader<'a> for Typst<'a> {
    fn scan(&mut self) -> &mut Scan<'a> {
        &mut self.scan
    }

    fn all(&mut self) -> Found<Vec<Part>> {
        let line = self.sequence(None, Until::End)?;
        Ok(self.scan.stack.list(line))
    }
}

impl Typst<'_> {
    fn unknown(&self, from: usize, name: &str) -> Refusal {
        Refusal::of(from..self.scan.at.place(), Problem::MathName(name.to_owned()))
    }

    fn ends(&self, until: Until) -> bool {
        match (self.scan.at.byte(), until) {
            (None, _) | (Some(b',' | b';' | b')'), Until::Argument) => true,
            (Some(_), Until::Bracket) => self.scan.at.rest().starts_with("|]") || self.closes(),
            _ => false,
        }
    }

    /// Parts side by side; a table when they have rows, parted by a backslash at the end of a line, or places to align
    /// at, which are `&`.
    fn sequence(&mut self, voice: Voice, until: Until) -> Found<Line> {
        let line = self.scan.stack.line();
        let mut rows: Vec<Vec<Cell>> = Vec::new();
        let mut row = Vec::new();
        let mut worded = false;
        loop {
            let spaced = self.skip();
            if self.ends(until) {
                break;
            }
            let aligns = self.scan.at.eat("&");
            if aligns || self.breaks() {
                row.push(self.cell(line));
                if !aligns {
                    self.scan.at.take(1);
                    rows.push(std::mem::take(&mut row));
                }
                worded = false;
                continue;
            }
            let part = match self.lone(voice) {
                Some(letter) => letter,
                None => self.expression(0, voice, "")?.part(),
            };
            let words = matches!(part, Part::Words(_));
            if spaced && (worded || words) && !self.scan.stack.is_empty(line) {
                self.scan.stack.push(line, room::ems(0.25));
            }
            worded = words;
            self.scan.stack.push(line, part);
        }
        if rows.is_empty() && row.is_empty() {
            return Ok(line);
        }
        if !row.is_empty() || !self.scan.stack.is_empty(line) {
            row.push(self.cell(line));
            rows.push(row);
        }
        let one = matches!(&rows[..], [row] if row.len() == 1);
        let grid = if rows.iter().any(|row| row.len() > 1) { Grid::Pairs } else { Grid::Lines };
        if one {
            rows.into_iter().flatten().flat_map(|cell| cell.parts).for_each(|part| self.scan.stack.push(line, part));
        } else {
            self.scan.stack.push(line, Part::Table(grid, rows));
        }
        Ok(line)
    }

    /// The letter ahead when nothing that follows belongs to it, as is so for most of what is typed.
    fn lone(&mut self, voice: Voice) -> Option<Part> {
        let mut after = self.scan.at;
        let letter = after.take(1);
        let alone = letter.starts_with(|letter: char| letter.is_ascii_alphabetic())
            && self.scan.depth > 0
            && after.byte().is_none_or(|next| next.is_ascii() && !next.is_ascii_alphanumeric());
        let follows =
            |next: u8| !next.is_ascii() || matches!(next, b'^' | b'_' | b'/' | b'\'' | b'!' | b'(' | b'[' | b'{');
        if !alone || Self::past(after).byte().is_some_and(follows) {
            return None;
        }
        self.scan.at = after;
        Some(letters::name(letter, voice))
    }

    /// The parts of a line so far, as a cell.
    fn cell(&mut self, line: Line) -> Cell {
        Cell { parts: self.scan.stack.list(line), align: Align::None, lines: Lines::default() }
    }

    /// Whether a backslash that ends a line is ahead.
    fn breaks(&self) -> bool {
        self.scan.at.byte() == Some(b'\\') && self.scan.at.second().is_none_or(|byte| byte.is_ascii_whitespace())
    }
}

/// Every name that is no symbol.
#[cfg(test)]
pub fn names() -> impl Iterator<Item = &'static str> {
    table::NAMES.all()
}
