use super::command::Command;

/// What closes a line, and the byte of what opened it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    /// The end of the formula.
    End,
    Brace(usize),
    /// The second dollar of math among words.
    Dollar(usize),
    /// A brace too, around rows.
    Stack(usize),
    Bracket(usize),
    Right(usize),
    /// `\end`, whose name the caller reads, around rows of cells.
    Table(usize),
    /// The same around a line.
    Named(usize),
    Group(usize),
}

/// What ended a line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// What closes it, which is read.
    Done,
    /// The end of a cell.
    Cell,
    /// The end of a row.
    Row,
}

impl Closing {
    /// The byte of what opened the line, or nothing for the whole formula.
    pub const fn opened(self) -> Option<usize> {
        match self {
            Self::End => None,
            Self::Brace(open)
            | Self::Dollar(open)
            | Self::Stack(open)
            | Self::Bracket(open)
            | Self::Right(open)
            | Self::Table(open)
            | Self::Named(open)
            | Self::Group(open) => Some(open),
        }
    }

    /// Whether this closes the line, or nothing when it closes no line at all.
    pub const fn ended(self, byte: u8, command: Option<Command>) -> Option<bool> {
        match (byte, command) {
            (b'}', _) => Some(matches!(self, Self::Brace(_) | Self::Stack(_))),
            (b'$', _) if matches!(self, Self::Dollar(_)) => Some(true),
            (b']', _) if matches!(self, Self::Bracket(_)) => Some(true),
            (_, Some(Command::Right)) => Some(matches!(self, Self::Right(_))),
            (_, Some(Command::End)) => Some(matches!(self, Self::Table(_) | Self::Named(_))),
            (_, Some(Command::Ungroup)) => Some(matches!(self, Self::Group(_))),
            _ => None,
        }
    }

    /// Whether what it closes has cells or rows.
    pub const fn takes(self, stop: Stop) -> bool {
        matches!((self, stop), (Self::Table(_), _) | (Self::Stack(_), Stop::Row))
    }
}
