mod block;
mod set;
#[cfg(test)]
mod tests;

use block::Block;
pub use set::{Part, Set, Space, Text};

use crate::bars::Chart;
use crate::columns::Columns;
use crate::grid;
use crate::guy::Guy;
use crate::screen::Screen;
use crate::words::Line;

/// What is said to someone at a terminal: a few lines, a little in from the edge. It can be printed whole, or set line by
/// line where one moves around in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    blocks: Vec<Block>,
    /// What of a longer text is all that is here.
    partial: Option<String>,
}

impl Page {
    /// How far in its lines are.
    const EDGE: usize = grid::EDGE as usize;
    /// The least room in which two pages go next to each other.
    const TWO: usize = grid::SPLIT as usize;
    /// The least between them.
    const GAP: usize = grid::EDGE as usize;

    /// With this line under it.
    #[must_use]
    pub fn line(self, line: impl Into<Line>) -> Self {
        self.with(Block::Line(line.into()))
    }

    /// With these rows under it, and a blank line under those; none when there are no rows.
    #[must_use]
    pub fn rows<const N: usize>(self, rows: Columns<N>) -> Self {
        self.block(rows, false, false)
    }

    /// Adds rows that belong to the line above them, set in under it.
    #[must_use]
    pub fn under<const N: usize>(self, rows: Columns<N>) -> Self {
        self.block(rows, true, false)
    }

    /// The same, of rows that something can be done with: each is one thing they have.
    #[must_use]
    pub fn picks<const N: usize>(self, rows: Columns<N>) -> Self {
        self.block(rows, true, true)
    }

    /// As [`Self::picks`], of rows whose last cell is dropped where there is no room for it.
    #[must_use]
    pub fn listed<const N: usize>(self, rows: Columns<N>) -> Self {
        self.lines_of(rows, true)
    }

    /// The same, of rows nothing is done with.
    #[must_use]
    pub fn brief<const N: usize>(self, rows: Columns<N>) -> Self {
        self.lines_of(rows, false)
    }

    fn lines_of<const N: usize>(self, rows: Columns<N>, pick: bool) -> Self {
        if rows.0.is_empty() { self } else { self.with(Block::Listed { rows: rows.into(), pick }).gap() }
    }

    /// Adds the little guy and what he says, with a gap after him. He steps aside when that leaves too little room, or when
    /// the letters to draw him are missing.
    #[must_use]
    pub fn guy(self, guy: Guy, says: [Line; Guy::SAYS]) -> Self {
        self.with(Block::Guy(guy, says)).gap()
    }

    /// With a blank line under it.
    #[must_use]
    pub fn gap(self) -> Self {
        self.with(Block::Gap)
    }

    /// It, holding no more than `part` of a longer text.
    #[must_use]
    pub fn part(self, part: impl Into<String>) -> Self {
        Self { partial: Some(part.into()), ..self }
    }

    /// The columns it takes where nothing of it is cut or broken.
    fn wants(&self, space: Space) -> usize {
        self.blocks.iter().map(|block| block.wants(space)).max().unwrap_or(0)
    }

    /// Whether anything of it blinks: it is then set anew each time that does.
    #[must_use]
    pub fn blinks(&self) -> bool {
        self.blocks.iter().any(|block| match block {
            Block::Guy(..) => true,
            Block::Beside(pages) => pages.iter().any(Self::blinks),
            _ => false,
        })
    }

    /// What of a longer text is all that is here, if it is not all of it.
    #[must_use]
    pub fn partial(&self) -> Option<&str> {
        self.partial.as_deref()
    }

    /// With the eye meant to start at what comes next, where one cannot see all.
    #[must_use]
    pub fn here(self) -> Self {
        self.with(Block::Here)
    }

    /// With this text under it, which is drawn already, and a blank line under that; none when there is no text.
    #[must_use]
    pub fn drawn(self, text: impl Into<String>) -> Self {
        let text = text.into();
        if text.is_empty() { self } else { self.with(Block::Drawn(text)).gap() }
    }

    /// With this chart under it, and a blank line under that.
    #[must_use]
    pub fn chart(self, chart: Chart) -> Self {
        self.with(Block::Chart(Box::new(chart))).gap()
    }

    /// With these two next to each other under it, or one under the other where there is little room.
    #[must_use]
    pub fn beside(self, left: Self, right: Self) -> Self {
        self.with(Block::Beside([left, right])).gap()
    }

    /// With all of these under it, two and two next to each other.
    #[must_use]
    pub fn tiles(self, pages: impl IntoIterator<Item = Self>) -> Self {
        let mut pages = pages.into_iter();
        let mut all = self;
        while let Some(left) = pages.next() {
            all = match pages.next() {
                Some(right) => all.beside(left, right),
                None => all.then(left),
            };
        }
        all
    }

    /// With all of another page under it.
    #[must_use]
    pub fn then(mut self, page: Self) -> Self {
        self.blocks.extend(page.blocks);
        self.partial = self.partial.or(page.partial);
        self
    }

    fn block<const N: usize>(self, rows: Columns<N>, under: bool, pick: bool) -> Self {
        if rows.0.is_empty() { self } else { self.with(Block::Rows { rows: rows.into(), under, pick }).gap() }
    }

    fn with(mut self, block: Block) -> Self {
        self.blocks.push(block);
        self
    }

    /// Its lines, as they go into this space. None is blank at the end.
    #[must_use]
    pub fn set(&self, space: Space) -> Vec<Set> {
        let mut lines = Vec::new();
        let mut picks = 0;
        let mut here = None;
        for block in &self.blocks {
            if matches!(block, Block::Here) {
                here = Some(lines.len());
            }
            block.set(space, &mut picks, &mut lines);
        }
        if let Some(line) = here.and_then(|at| lines.get_mut(at)) {
            line.here = true;
        }
        while lines.last().is_some_and(Set::is_blank) {
            lines.pop();
        }
        lines
    }

    /// It as this screen shows it, with a blank line at its end.
    #[must_use]
    pub fn draw(&self, screen: &Screen) -> String {
        let set = self.set(screen.space()).into_iter();
        let lines = match screen.room() {
            Some(room) => set.flat_map(|line| line.wrap(room)).collect::<Vec<_>>(),
            None => set.collect(),
        };
        lines.iter().map(|line| line.draw(screen)).chain(["\n".to_owned()]).collect()
    }
}
