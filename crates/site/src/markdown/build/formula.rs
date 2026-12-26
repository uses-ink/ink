//! Formulas: between dollars, or in a block of code called `math`.

use std::ops::Range;

use model::math::Part;
use model::{Diagnostic, Formula, Problem};

use super::Builder;
use super::frame::{Block, Inline};
use crate::markdown::Spot;

impl Builder<'_> {
    /// A formula, or its source as code when ink cannot draw it.
    pub(super) fn math(&mut self, typed: String, display: bool, range: Range<usize>) {
        let inline = match self.drawn(&typed, self.source.lines.spot(range.clone())) {
            Ok(parts) => Inline::Math(Formula { typed, display, parts }),
            Err(fault) => {
                if let Some(fault) = fault {
                    let at = self.source.within(range, &typed, fault.at);
                    self.notes.push(self.source.lines.spot(at).note(fault.problem));
                }
                Inline::Code(typed)
            }
        };
        self.inline(inline);
    }

    /// The parts of a formula; an error with nothing in it when this file has had enough drawn, which is noted once.
    fn drawn(&mut self, typed: &str, spot: Spot) -> Result<Vec<Part>, Option<math::Fault>> {
        if let Err(first) = self.math.spend(typed.len().max(Self::FORMULA)) {
            if first {
                self.notes.push(spot.note(Problem::MathBig));
            }
            return Err(None);
        }
        math::read(self.notation, typed, self.depth).map_err(Some)
    }

    /// A block called `math` is a formula on lines of its own, as GitHub has it; `false` when it cannot be drawn.
    pub(super) fn fenced(&mut self, typed: &str, spot: Spot) -> bool {
        let typed = typed.trim_end();
        match self.drawn(typed, spot) {
            Ok(parts) => {
                let formula = Formula { typed: typed.to_owned(), display: true, parts };
                self.block(Block::Paragraph(vec![Inline::Math(formula)]));
                return true;
            }
            Err(Some(fault)) => {
                let above = typed.get(..fault.at.start).map_or(0, |before| before.matches('\n').count());
                self.notes.push(Diagnostic::on(spot.line + 1 + above, fault.problem));
            }
            Err(None) => {}
        }
        false
    }
}
