use std::ops::RangeInclusive;

use super::{Cite, Inline, Level, Piece};
use crate::Anchor;

/// A block of a document. `N` is what a footnote reference holds: a [`Cite`] once the document is whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block<T, N = Cite> {
    /// Text that is not a paragraph: the content of a tight list item, as pandoc's `Plain`.
    Plain(Vec<Inline<T, N>>),
    /// A paragraph.
    Paragraph(Vec<Inline<T, N>>),
    /// A heading with the anchor other pages and the table of contents link to.
    Heading {
        /// How deep it is.
        level: Level,
        /// Its id on the page.
        anchor: Anchor,
        /// Its text.
        text: Vec<Inline<T, N>>,
    },
    /// A quotation, or a callout when it carries a kind.
    Quote {
        /// The callout kind, for `> [!NOTE]`.
        callout: Option<Callout>,
        /// What it quotes.
        blocks: Vec<Block<T, N>>,
    },
    /// Code, with the language it says it is in.
    Code {
        /// The language after the opening fence.
        lang: Option<String>,
        /// What it is called, often the file it is from.
        title: Option<String>,
        /// The lines its writer points at.
        highlight: Highlight,
        /// The code as written, in its parts.
        code: Vec<Piece>,
    },
    /// A list, numbered from `start` when it has one.
    List {
        /// The first number, for numbered lists.
        start: Option<u64>,
        /// Its items.
        items: Vec<Item<T, N>>,
    },
    /// A table: one alignment per column, a header row, body rows of cells.
    Table {
        /// One alignment per column.
        align: Vec<Align>,
        /// The header row's cells.
        head: Vec<Vec<Inline<T, N>>>,
        /// The body rows, each a list of cells.
        rows: Vec<Vec<Vec<Inline<T, N>>>>,
    },
    /// Terms and what each means.
    Definitions(Vec<Definition<T, N>>),
    /// A thematic break.
    Rule,
}

/// One item of a list; `task` is a checkbox and whether it is ticked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item<T, N = Cite> {
    /// The checkbox, if the item is a task.
    pub task: Option<bool>,
    /// The item's content.
    pub blocks: Vec<Block<T, N>>,
}

/// A term and what it means, which one term may do in more ways than one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition<T, N = Cite> {
    /// The term.
    pub term: Vec<Inline<T, N>>,
    /// What it means, each on its own.
    pub meanings: Vec<Vec<Block<T, N>>>,
}

/// The lines of a block of code that its writer points at, counted from 1.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Highlight(pub Vec<RangeInclusive<usize>>);

impl Highlight {
    /// Whether this line is one of them.
    #[must_use]
    pub fn holds(&self, line: usize) -> bool {
        self.0.iter().any(|lines| lines.contains(&line))
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The kind of a callout (`> [!NOTE]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display)]
pub enum Callout {
    /// Something to know.
    Note,
    /// Something helpful.
    Tip,
    /// Something important.
    Important,
    /// A risk.
    Warning,
    /// A danger.
    Caution,
}

/// How a table column is aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// As the text flows.
    None,
    /// Left.
    Left,
    /// Centred.
    Center,
    /// Right, for numbers.
    Right,
}
