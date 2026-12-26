use model::math::{Cell, Grid, Lines, Part};
use model::{Align, Flaw};

use super::function::one;
use super::given::Given;
use super::table::{Function, closing};
use super::value::Value;
use crate::fence::Fence;
use crate::reader::{Found, Refusal};

impl Given<'_> {
    /// A matrix, a vector or the cases of a definition.
    pub(super) fn matrix(self, function: Function) -> Found<Part> {
        let wrong = || self.wrong(Flaw::Argument);
        let cases = matches!(function, Function::Cases);
        let mut align = if cases { Align::Left } else { Align::None };
        let mut open = Some(if cases { '{' } else { '(' });
        let (mut reverse, mut line) = (false, None);
        for (name, value) in &self.named {
            match (*name, value) {
                ("delim", Value::Nothing) => open = None,
                ("delim", Value::Word(sign)) => {
                    let sign = if sign == "||" { "‖" } else { sign.as_str() };
                    let mut signs = sign.chars();
                    open = signs.next().filter(|sign| closing(*sign).is_some());
                    if open.is_none() || signs.next().is_some() {
                        return Err(wrong());
                    }
                }
                ("align", Value::Word(side)) if !cases => {
                    align = match side.as_str() {
                        "left" | "start" => Align::Left,
                        "center" => Align::None,
                        "right" | "end" => Align::Right,
                        _ => return Err(wrong()),
                    }
                }
                ("augment", Value::Nothing) => line = None,
                ("augment", Value::Number(at)) if matches!(function, Function::Mat) => line = Some(*at),
                ("reverse", Value::Flag(flag)) if cases => reverse = *flag,
                _ => return Err(wrong()),
            }
        }
        let cell = |part| {
            let parts = if let Part::Row(parts) = part { parts } else { vec![part] };
            Cell { parts, align, lines: Lines::default() }
        };
        let close = open.and_then(closing);
        let fence = match (cases, reverse) {
            (false, _) => Fence { open: open.map(one), close: close.map(one) },
            (true, false) => Fence { open: open.map(one), close: None },
            (true, true) => Fence { open: None, close: close.map(one) },
        };
        let mut rows: Vec<_> = if matches!(function, Function::Mat) {
            let mut parts = self.parts.into_iter();
            let mut before = 0;
            let mut rows: Vec<Vec<Cell>> = Vec::with_capacity(self.rows.len() + 1);
            for end in self.rows {
                rows.push(parts.by_ref().take(end - before).map(cell).collect());
                before = end;
            }
            if parts.len() > 0 {
                rows.push(parts.map(cell).collect());
            }
            rows
        } else {
            self.parts.into_iter().map(|part| columns(part).into_iter().map(cell).collect()).collect()
        };
        if let Some(at) = line {
            let width = rows.iter().map(Vec::len).max().unwrap_or_default();
            let column = if at < 0 { width.checked_sub(at.unsigned_abs()) } else { Some(at.unsigned_abs()) };
            let Some(last) = column.and_then(|column| column.checked_sub(1)).filter(|last| *last < width) else {
                return Err(Refusal::new(self.at, Flaw::Argument));
            };
            for cell in rows.iter_mut().filter_map(|row| row.get_mut(last)) {
                cell.lines = Lines { end: true, ..cell.lines };
            }
        }
        Ok(fence.around(vec![Part::Table(Grid::Loose, rows)]))
    }
}

/// The parts of one row, which `&` parts.
fn columns(part: Part) -> Vec<Part> {
    match part {
        Part::Table(Grid::Pairs, mut rows) if rows.len() == 1 => {
            rows.pop().into_iter().flatten().map(|cell| Part::from_iter(cell.parts)).collect()
        }
        part => vec![part],
    }
}
