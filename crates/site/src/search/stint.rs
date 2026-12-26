use std::cell::Cell;

use model::Plain;

/// A stretch of work between two looks at the clock, for who has only so much time: to look takes time too. Once it is over
/// it stays so.
pub struct Stint<'a> {
    more: &'a dyn Fn() -> bool,
    left: Cell<usize>,
    over: Cell<bool>,
}

impl<'a> Stint<'a> {
    /// The work in one, counted in bytes that are only gone through: well under a millisecond, and thousands of looks long.
    pub const WORK: usize = 1 << 18;
    /// What a byte counts that is made plain.
    const MADE: usize = 256;

    /// As long as there is `more` time, which is asked for the first time after the first of them.
    pub fn new(more: &'a dyn Fn() -> bool) -> Self {
        Self { more, left: Cell::new(Self::WORK), over: Cell::new(false) }
    }

    /// Looks at the clock now: whether there is more time.
    pub fn ask(&self) -> bool {
        self.over.set(self.over.get() || !(self.more)());
        self.left.set(Self::WORK);
        !self.over.get()
    }

    /// Whether there is time for so much work.
    pub fn goes(&self, work: usize) -> bool {
        match self.left.get().checked_sub(work) {
            Some(left) => self.left.set(left),
            None => return self.ask(),
        }
        !self.over.get()
    }

    /// Whether there is time to make these bytes plain.
    pub(super) fn makes(&self, bytes: usize) -> bool {
        self.goes(bytes.saturating_mul(Self::MADE))
    }

    /// Whether it ended before the work did.
    #[must_use]
    pub fn over(&self) -> bool {
        self.over.get()
    }

    /// A text as `made` makes it; `None` without the time for it.
    pub fn made(&self, text: &str, made: fn(&str) -> String) -> Option<String> {
        let pieces = Plain::pieces(text, Self::WORK / Self::MADE);
        pieces.map(|piece| self.makes(piece.len()).then(|| made(piece))).collect()
    }
}

#[cfg(test)]
mod tests;
