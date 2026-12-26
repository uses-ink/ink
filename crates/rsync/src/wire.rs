mod number;
mod reader;
mod writer;

pub use reader::Reader;
pub use writer::Writer;

/// Which file of the list something is about, or what is said in place of one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Index {
    /// The file at this place in the sorted list.
    File(usize),
    /// A phase is over.
    Done,
    /// Counts of what was deleted follow.
    Swept,
}

/// What a frame holds, once both sides wrap all they send in frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::FromRepr)]
#[repr(u8)]
pub enum Tag {
    /// The protocol itself.
    Bytes = 0,
    /// A failure with one file, in words.
    Missed = 1,
    /// Something to show.
    Said = 2,
    /// A failure, in words.
    Error = 3,
    /// A warning, in words.
    Warning = 4,
    /// The sender could not read something.
    Unread = 22,
    /// Nothing: it shows the other side is there.
    Noop = 42,
    /// The other side ends, with this code.
    Exit = 86,
    /// A file arrived.
    Success = 100,
    /// A file was deleted.
    Deleted = 101,
    /// A file asked for will not come.
    Unsent = 102,
}

impl Tag {
    /// Added to a tag on the wire.
    const BIAS: u8 = 7;
}
