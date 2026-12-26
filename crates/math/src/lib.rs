//! Formulas, read from the languages writers type them in. Both readers go once over the text and make no tree of
//! their own; what nests too deep is refused, and nothing in a text can make more work than its length.

mod class;
mod cursor;
mod fence;
mod latex;
mod letters;
mod names;
mod reader;
mod room;
#[cfg(test)]
mod shown;
mod stack;
#[cfg(test)]
mod tests;
mod typst;

use model::math::{Notation, Part};

pub use reader::Fault;

use latex::Latex;
use reader::Reader as _;
use typst::Typst;

/// The parts of the formula `text`, which may nest `depth` deep.
///
/// # Errors
/// Why it cannot be drawn, and where.
pub fn read(notation: Notation, text: &str, depth: usize) -> Result<Vec<Part>, Fault> {
    match notation {
        Notation::Latex => Latex::read(text, depth),
        Notation::Typst => Typst::read(text, depth),
    }
}
