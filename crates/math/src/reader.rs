use std::ops::Range;

use model::math::Part;
use model::{Flaw, Problem};

use crate::cursor::Cursor;
use crate::stack::Stack;

/// Why a formula cannot be drawn, and the bytes of it where that is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// Why.
    pub problem: Problem,
    /// Where; nothing at the end when something is missing there.
    pub at: Range<usize>,
}

/// A fault on its way out. In a box, since every part that is read is passed back beside the room for one.
pub struct Refusal(pub Box<Fault>);

pub type Found<T> = Result<T, Refusal>;

impl Refusal {
    #[cold]
    pub fn of(at: Range<usize>, problem: Problem) -> Self {
        Self(Box::new(Fault { problem, at }))
    }

    pub fn new(at: Range<usize>, flaw: Flaw) -> Self {
        Self::of(at, Problem::MathSyntax(flaw))
    }

    /// The fault of a bracket at a byte that nothing closes.
    pub fn open(at: usize) -> Self {
        Self::new(at..at + 1, Flaw::Open)
    }
}

/// A place in a formula, and how much deeper what is there may nest.
pub struct Scan<'a> {
    pub at: Cursor<'a>,
    pub depth: usize,
    /// What was read and is still in no part.
    pub stack: Stack,
}

/// A language formulas are typed in: a new one says how it reads, and gets the rest from here.
pub trait Reader<'a>: Sized + From<Scan<'a>> {
    fn scan(&mut self) -> &mut Scan<'a>;

    /// All parts of the formula.
    fn all(&mut self) -> Found<Vec<Part>>;

    fn read(text: &'a str, depth: usize) -> Result<Vec<Part>, Fault> {
        let scan = Scan { at: Cursor::new(text), depth, stack: Stack::default() };
        Self::from(scan).all().map_err(|Refusal(fault)| *fault)
    }

    /// The fault of what was read since a byte, or of the letter ahead when that is nothing.
    fn wrong(&mut self, from: usize, flaw: Flaw) -> Refusal {
        let at = self.scan().at;
        Refusal::new(if at.place() > from { from..at.place() } else { at.next() }, flaw)
    }

    /// What `read` reads, one level deeper.
    fn deeper<T>(&mut self, read: impl FnOnce(&mut Self) -> Found<T>) -> Found<T> {
        let depth = self.scan().depth;
        let Some(inner) = depth.checked_sub(1) else {
            let at = self.scan().at;
            return Err(Refusal::of(at.next(), Problem::MathBig));
        };
        self.scan().depth = inner;
        let found = read(self);
        self.scan().depth = depth;
        found
    }
}
