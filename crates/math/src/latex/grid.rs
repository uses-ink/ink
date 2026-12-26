use model::math::{Cell, Grid, Lines, Part, Strut};
use model::{Align, Flaw};
use smol_str::SmolStr;

use super::{Closing, Latex, Stop};
use crate::fence::Fence;
use crate::letters::Font;
use crate::reader::{Found, Reader as _, Refusal};

/// What a kind of table says of its cells and of what is around it.
struct Plan {
    grid: Grid,
    columns: Vec<(Align, Lines)>,
    /// The alignment of columns nothing is said of.
    align: Align,
    fence: Fence,
}

impl Plan {
    fn new(grid: Grid, align: Align) -> Self {
        Self { grid, columns: Vec::new(), align, fence: Fence::default() }
    }

    fn between(self, open: &'static str, close: &'static str) -> Self {
        Self { fence: Fence::new(open, close), ..self }
    }

    fn cell(&self, at: usize, parts: Vec<Part>, above: bool) -> Cell {
        let (align, lines) = self.columns.get(at).copied().unwrap_or((self.align, Lines::default()));
        Cell { parts, align, lines: Lines { above, ..lines } }
    }
}

impl Latex<'_> {
    /// A table whose `\begin`, at byte `from`, was just read.
    pub(super) fn begin(&mut self, from: usize, font: Option<Font>) -> Found<Part> {
        let (name, named) = self.raw()?;
        let part = if let Some(plan) = self.plan(name, named)? {
            self.rows(plan, Closing::Table(from))?
        } else {
            let (line, _) = self.deeper(|reader| reader.line(font, Closing::Named(from)))?;
            self.0.stack.one(line)
        };
        let (ended, at) = self.raw()?;
        if ended == name {
            Ok(part)
        } else {
            Err(Refusal::new(at..at + ended.len().max(1), Flaw::End(name.to_owned())))
        }
    }

    pub(super) fn substack(&mut self) -> Found<Part> {
        self.skip();
        let from = self.0.at.place();
        if !self.0.at.eat("{") {
            return Err(self.wrong(from, Flaw::Missing));
        }
        self.rows(Plan::new(Grid::Tight, Align::None), Closing::Stack(from))
    }

    /// How the table of a name is set, what the name takes read; none for one that is a line like any other.
    fn plan(&mut self, name: &str, from: usize) -> Found<Option<Plan>> {
        let kind = name.strip_suffix('*').unwrap_or(name);
        let loose = Plan::new(Grid::Loose, Align::None);
        let left = || Fence { open: Some(SmolStr::new_static("{")), close: None };
        let right = || Fence { open: None, close: Some(SmolStr::new_static("}")) };
        Ok(Some(match kind {
            "equation" | "math" | "displaymath" => return Ok(None),
            "align" | "aligned" | "split" | "eqnarray" | "flalign" => Plan::new(Grid::Pairs, Align::None),
            "alignat" | "alignedat" => {
                self.raw()?;
                Plan::new(Grid::Pairs, Align::None)
            }
            "gather" | "gathered" | "multline" => Plan::new(Grid::Lines, Align::None),
            "array" => Plan { columns: self.columns()?, ..loose },
            "darray" => Plan { columns: self.columns()?, ..Plan::new(Grid::Wide, Align::None) },
            "subarray" => Plan { columns: self.columns()?, ..Plan::new(Grid::Tight, Align::None) },
            "cases" => Plan { fence: left(), ..Plan::new(Grid::Loose, Align::Left) },
            "dcases" => Plan { fence: left(), ..Plan::new(Grid::Wide, Align::Left) },
            "rcases" => Plan { fence: right(), ..Plan::new(Grid::Loose, Align::Left) },
            "drcases" => Plan { fence: right(), ..Plan::new(Grid::Wide, Align::Left) },
            "matrix" | "smallmatrix" | "pmatrix" | "bmatrix" | "Bmatrix" | "vmatrix" | "Vmatrix" => {
                let align = if kind.len() < name.len() { self.aligned()? } else { Align::None };
                let plan = Plan { align, ..loose };
                match kind {
                    "pmatrix" => plan.between("(", ")"),
                    "bmatrix" => plan.between("[", "]"),
                    "Bmatrix" => plan.between("{", "}"),
                    "vmatrix" => plan.between("|", "|"),
                    "Vmatrix" => plan.between("‖", "‖"),
                    _ => plan,
                }
            }
            _ => return Err(Refusal::new(from..from + name.len().max(1), Flaw::Environment(name.to_owned()))),
        }))
    }

    /// The alignment a matrix with a star may give in brackets.
    fn aligned(&mut self) -> Found<Align> {
        self.skip();
        let from = self.0.at.place();
        if !self.0.at.eat("[") {
            return Ok(Align::None);
        }
        let align = Self::align(self.0.at.take(1)).filter(|_| self.0.at.eat("]"));
        align.ok_or_else(|| self.wrong(from, Flaw::Columns))
    }

    fn align(letter: &str) -> Option<Align> {
        match letter {
            "l" => Some(Align::Left),
            "c" => Some(Align::None),
            "r" => Some(Align::Right),
            _ => None,
        }
    }

    /// The columns of an array, each with the lines beside it; several lines in a row are one.
    fn columns(&mut self) -> Found<Vec<(Align, Lines)>> {
        let (text, from) = self.raw()?;
        let wrong = || Refusal::new(from..from + text.len().max(1), Flaw::Columns);
        let mut columns: Vec<(Align, Lines)> = Vec::new();
        let mut first = false;
        for letter in text.split("").filter(|letter| !letter.trim().is_empty()) {
            match (letter, columns.last_mut()) {
                ("|" | ":", Some((_, lines))) => lines.end = true,
                ("|" | ":", None) => first = true,
                _ => {
                    let align = Self::align(letter).ok_or_else(wrong)?;
                    let start = first && columns.is_empty();
                    columns.push((align, Lines { start, ..Lines::default() }));
                }
            }
        }
        if columns.is_empty() { Err(wrong()) } else { Ok(columns) }
    }

    /// The rows of a table, to what closes it.
    fn rows(&mut self, plan: Plan, closing: Closing) -> Found<Part> {
        let mut above = self.rules();
        let (mut rows, mut row) = (Vec::new(), Vec::with_capacity(plan.columns.len()));
        loop {
            let (line, stop) = self.deeper(|reader| reader.line(None, closing))?;
            let parts = self.0.stack.list(line);
            row.push(plan.cell(row.len(), parts, above));
            match stop {
                Stop::Cell => {}
                Stop::Row => {
                    if self.0.at.eat("[") {
                        let depth = self.length()?;
                        let from = self.0.at.place();
                        if !self.0.at.eat("]") {
                            return Err(self.wrong(from, Flaw::Length));
                        }
                        let strut =
                            depth.map(|depth| Part::Strut(Box::new(Strut { height: None, depth: Some(depth) })));
                        row.last_mut().into_iter().for_each(|cell: &mut Cell| cell.parts.extend(strut.clone()));
                    }
                    let columns = row.len();
                    rows.push(std::mem::replace(&mut row, Vec::with_capacity(columns)));
                    above = self.rules();
                }
                Stop::Done => {
                    rows.push(row);
                    break;
                }
            }
        }
        if rows.len() > 1 && rows.last().is_some_and(|row| row.iter().all(|cell| cell.parts.is_empty())) {
            rows.pop();
            rows.last_mut().into_iter().flatten().for_each(|cell| cell.lines.below = above);
        }
        Ok(plan.fence.around(vec![Part::Table(plan.grid, rows)]))
    }

    /// Whether lines go across the table here.
    fn rules(&mut self) -> bool {
        let mut any = false;
        loop {
            self.skip();
            if !self.0.at.eat("\\hline") && !self.0.at.eat("\\hdashline") {
                return any;
            }
            any = true;
        }
    }
}
