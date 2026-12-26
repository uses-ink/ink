//! Whether what does not wrap may be wider than the page, so that keys have to be able to scroll it.

mod formula;
#[cfg(test)]
mod tests;

use model::{Inline, Link, Piece};

/// How wide something that does not wrap is, counted in characters of a fixed width.
pub struct Room(usize);

impl Room {
    /// What fits the narrowest page, a phone 320 px wide, with room to spare for a quote or a list around it.
    const FITS: usize = 20;
    /// The most a tab is wide.
    const TAB: usize = 8;
    /// What stands between two columns of a table.
    const GAP: usize = 2;

    /// That of code: its longest line.
    pub fn code(code: &[Piece]) -> Self {
        let text: String = code.iter().map(|piece| piece.text.as_str()).collect();
        Self(text.lines().map(Self::columns).max().unwrap_or(0))
    }

    /// That of a table: the widest cell of each column, beside each other.
    pub fn table(head: &[Vec<Inline<Link>>], rows: &[Vec<Vec<Inline<Link>>>]) -> Self {
        let mut widths = vec![0; head.len()];
        for row in std::iter::once(head).chain(rows.iter().map(Vec::as_slice)) {
            for (width, cell) in widths.iter_mut().zip(row) {
                *width = Self::cell(cell).max(*width);
            }
        }
        Self(Self::beside(widths))
    }

    /// Columns of these widths, with what stands between them.
    fn beside(widths: Vec<usize>) -> usize {
        widths.into_iter().map(|width| width.saturating_add(Self::GAP)).fold(0, usize::saturating_add)
    }

    /// A picture or a formula is as wide as it is drawn, which its words do not say.
    fn cell(cell: &[Inline<Link>]) -> usize {
        let drawn = Inline::deep(cell).any(|inline| matches!(inline, Inline::Picture { .. } | Inline::Math(_)));
        if drawn { usize::MAX } else { Self::columns(&Inline::plain(cell)) }
    }

    fn columns(line: &str) -> usize {
        let wide = |c: char| match c {
            '\t' => Self::TAB,
            c if c.is_ascii() => 1,
            _ => 2,
        };
        line.chars().map(wide).sum()
    }

    /// What says that keys may stop here, when it may not fit.
    pub fn stop(&self) -> Option<u8> {
        (self.0 > Self::FITS).then_some(0)
    }
}
