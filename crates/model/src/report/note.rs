use std::ops::Range;

use crate::{Code, Problem};

/// Something ink noticed in a file, and where.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Diagnostic {
    /// What it is.
    pub problem: Problem,
    /// The line it is on, counted from 1.
    pub line: Option<usize>,
    /// The bytes of that line it is about, when it is about less than the whole line.
    pub columns: Option<Range<usize>>,
}

impl Diagnostic {
    /// A problem on a line, counted from 1.
    #[must_use]
    pub fn on(line: usize, problem: Problem) -> Self {
        Self { problem, line: Some(line), columns: None }
    }

    /// The same diagnostic, about these bytes of its line.
    #[must_use]
    pub fn within(self, columns: Range<usize>) -> Self {
        Self { columns: Some(columns), ..self }
    }

    /// The bytes of `text`, the file it is in as that was read, that it is about: its columns, or the whole of its line.
    #[must_use]
    pub fn span(&self, text: &str) -> Option<Range<usize>> {
        let above = self.line?.checked_sub(1)?;
        let mut lines = text.split_inclusive('\n');
        let start = lines.by_ref().take(above).map(str::len).sum::<usize>();
        let end = start + lines.next()?.trim_end().len();
        let columns = self.columns.clone().map(|columns| start + columns.start..start + columns.end);
        // Whole letters of that line, whoever counted: what draws them cuts the text there.
        let whole = |at: usize| text.floor_char_boundary(at.min(end));
        Some(columns.map_or(start..end, |at| whole(at.start)..whole(at.end)))
    }

    /// The code of its problem.
    #[must_use]
    pub fn code(&self) -> Code {
        Code::from(&self.problem)
    }
}

/// A problem of a whole file.
impl From<Problem> for Diagnostic {
    fn from(problem: Problem) -> Self {
        Self { problem, line: None, columns: None }
    }
}
