use model::{Align, Callout, Level, Mark};
use pulldown_cmark::{Alignment, BlockQuoteKind, HeadingLevel};

use super::footnotes::Label;
use crate::markdown::{Fence, Ref, Spot};

/// A block of a document still being read, its footnotes not numbered yet.
pub type Block = model::Block<Ref, Label>;
/// An inline of a document still being read.
pub type Inline = model::Inline<Ref, Label>;
/// A list item of a document still being read.
pub type Item = model::Item<Ref, Label>;

/// A term and its meanings in a document still being read.
pub type Definition = model::Definition<Ref, Label>;

/// An element still open, with what it holds so far.
pub enum Frame {
    Paragraph(Vec<Inline>),
    Heading(Level, Vec<Inline>, Spot),
    Quote(Option<Callout>, Vec<Block>),
    Code(Fence, String, Spot),
    List(Option<u64>, Vec<Item>),
    Item(Option<bool>, Vec<Block>, Vec<Inline>),
    Footnote(String, Spot, Vec<Block>),
    /// A quote, list or item past the depth limit: its text joins the nearest container that fits.
    Flat(Vec<Inline>),
    Table(Table),
    Cell(Vec<Inline>),
    Definitions(Vec<Definition>),
    /// A term of definitions.
    Term(Vec<Inline>),
    /// One meaning of the last term, held as an item's content is.
    Meaning(Vec<Block>, Vec<Inline>),
    Span(Mark, Vec<Inline>),
    Link(Ref, Option<String>, Vec<Inline>),
    Picture(Ref, Option<String>, String, Spot),
    /// A block of HTML, which is only looked at.
    Html(String, Spot),
}

/// A table still open.
#[derive(Default)]
pub struct Table {
    pub align: Vec<Align>,
    pub head: Vec<Vec<Inline>>,
    pub rows: Vec<Vec<Vec<Inline>>>,
    pub row: Vec<Vec<Inline>>,
}

impl Frame {
    /// Whether this element counts against the depth limit: the ones that hold others of their kind.
    pub fn nests(&self) -> bool {
        matches!(
            self,
            Self::Quote(..)
                | Self::List(..)
                | Self::Item(..)
                | Self::Definitions(..)
                | Self::Meaning(..)
                | Self::Span(..)
                | Self::Link(..)
                | Self::Picture(..)
        )
    }

    pub fn title(title: &str) -> Option<String> {
        (!title.is_empty()).then(|| title.to_owned())
    }

    pub fn level(level: HeadingLevel) -> Level {
        match level {
            HeadingLevel::H1 => Level::One,
            HeadingLevel::H2 => Level::Two,
            HeadingLevel::H3 => Level::Three,
            HeadingLevel::H4 => Level::Four,
            HeadingLevel::H5 => Level::Five,
            HeadingLevel::H6 => Level::Six,
        }
    }

    pub fn callout(kind: BlockQuoteKind) -> Callout {
        match kind {
            BlockQuoteKind::Note => Callout::Note,
            BlockQuoteKind::Tip => Callout::Tip,
            BlockQuoteKind::Important => Callout::Important,
            BlockQuoteKind::Warning => Callout::Warning,
            BlockQuoteKind::Caution => Callout::Caution,
        }
    }

    pub fn align(align: Alignment) -> Align {
        match align {
            Alignment::None => Align::None,
            Alignment::Left => Align::Left,
            Alignment::Center => Align::Center,
            Alignment::Right => Align::Right,
        }
    }
}
