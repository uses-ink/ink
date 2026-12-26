use std::fmt;

/// A table of HTML, cell by cell.
#[derive(Debug, Default)]
pub struct Table {
    /// Where it began.
    pub start: usize,
    /// Whether a cell goes over several rows, which one of markdown cannot.
    pub tall: bool,
    /// How many columns wide the cell that is open is.
    open: Option<usize>,
    headed: bool,
    rows: Vec<Vec<String>>,
}

impl Table {
    /// An empty one that began there.
    pub fn new(start: usize) -> Self {
        Self { start, ..Self::default() }
    }

    /// Opens a row.
    pub fn row(&mut self) {
        self.rows.push(Vec::new());
    }

    /// Opens a cell so many columns wide; `head` when it names one.
    pub fn cell(&mut self, head: bool, wide: usize) {
        if self.rows.is_empty() {
            self.row();
        }
        self.headed |= head && self.rows.len() == 1;
        self.open = Some(wide);
    }

    /// Whether a cell is open.
    pub fn open(&self) -> bool {
        self.open.is_some()
    }

    /// Closes the cell, with these words in it.
    pub fn fill(&mut self, words: String) {
        if let Some((row, wide)) = self.rows.last_mut().zip(self.open.take()) {
            row.push(words);
            row.extend(std::iter::repeat_n(String::new(), wide.saturating_sub(1)));
        }
    }

    /// How many places one of markdown has, where each row is as wide as the widest.
    pub fn places(&self) -> usize {
        self.rows.len().saturating_mul(self.width())
    }

    fn width(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or_default()
    }

    /// Its cells one below the other, when it is only there to put them in a place.
    pub fn loose(&self) -> Option<Vec<&str>> {
        let one = self.rows.iter().all(|row| row.len() < 2);
        one.then(|| self.rows.iter().flatten().map(String::as_str).filter(|cell| !cell.is_empty()).collect())
    }
}

impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rows = || self.rows.iter().filter(|row| !row.is_empty());
        let width = self.width();
        let line = |f: &mut fmt::Formatter<'_>, row: &[String]| {
            f.write_str("|")?;
            (0..width).try_for_each(|at| write!(f, " {} |", row.get(at).map_or("", String::as_str)))
        };
        // One of markdown has a row of names, be it empty.
        let head = rows().next().filter(|_| self.headed);
        line(f, head.map_or(&[], Vec::as_slice))?;
        write!(f, "\n|{}", "---|".repeat(width))?;
        rows().skip(usize::from(self.headed)).try_for_each(|row| {
            f.write_str("\n")?;
            line(f, row)
        })
    }
}
