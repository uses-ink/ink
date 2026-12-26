#[cfg(test)]
mod tests;

use look::structure;
use model::{Align, Inline, Link};
use unspliced::Class;

/// How a cell of a table stands in its column.
pub struct Cell;

impl Cell {
    /// The most characters a cell has that is kept in one line: a day, or an amount of something.
    const SHORT: usize = 12;

    /// Where the words of column `n` start.
    pub fn class(align: &[Align], n: usize) -> Option<Class> {
        match align.get(n) {
            Some(Align::Right) => Some(structure::RIGHT),
            Some(Align::Center) => Some(structure::CENTER),
            _ => None,
        }
    }

    /// The same, and whether the cell stays in one line.
    pub fn classes(align: &[Align], n: usize, cell: &[Inline<Link>]) -> [Option<Class>; 2] {
        [Self::class(align, n), Self::whole(&Inline::plain(cell)).then_some(structure::WHOLE)]
    }

    /// Whether these are few words with a number among them, which says little when it is parted from its unit. One
    /// that no line would break in needs no telling.
    fn whole(text: &str) -> bool {
        let breaks = |c: char| c.is_whitespace() || matches!(c, '-' | '/');
        text.chars().count() <= Self::SHORT && text.contains(char::is_numeric) && text.trim().contains(breaks)
    }
}
