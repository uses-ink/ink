mod block;
mod inline;
mod level;
/// What a formula is made of.
pub mod math;
mod piece;
mod prose;
mod turn;
mod walk;
mod wording;

use icu_segmenter::WordSegmenter;
use icu_segmenter::options::WordBreakInvariantOptions;

use crate::Anchor;

pub use block::{Align, Block, Callout, Definition, Highlight, Item};
pub use inline::{Called, Cite, Inline, Link, Mark};
pub use level::Level;
pub use math::Formula;
pub use piece::{Piece, Token};
pub use prose::{Medium, Prose};
pub use turn::Turn;

/// A piece of writing as ink understands it. There is no variant for markup: what cannot be said here
/// cannot reach a page. `T` is what a link points at: unresolved while reading, a [`Link`] once assembled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc<T> {
    /// The body, in order.
    pub blocks: Vec<Block<T>>,
    /// Footnotes, in the order they are first referenced.
    pub notes: Vec<Footnote<T>>,
}

/// A footnote and the label the writer gave it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footnote<T> {
    /// The label as written (`[^goat]`).
    pub label: String,
    /// What the footnote says.
    pub blocks: Vec<Block<T>>,
}

impl<T> Doc<T> {
    /// A document with nothing in it.
    #[must_use]
    pub fn empty() -> Self {
        Self { blocks: Vec::new(), notes: Vec::new() }
    }

    /// Every block, those inside others too, in reading order, footnotes last.
    pub fn all(&self) -> impl Iterator<Item = &Block<T>> {
        Block::deep(&self.blocks).chain(self.notes.iter().flat_map(|note| Block::deep(&note.blocks)))
    }

    /// How many words it holds, code included, for a reading time.
    #[must_use]
    pub fn words(&self) -> usize {
        // Words as Unicode cuts them, with a dictionary where a script has no spaces between them.
        let cut = WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());
        let count =
            |text: &str| cut.segment_str(text).iter_with_word_type().filter(|(_, kind)| kind.is_word_like()).count();
        self.all()
            .map(|block| match block {
                Block::Code { code, .. } => code.iter().map(|piece| count(&piece.text)).sum::<usize>(),
                _ => block.lines().map(|line| count(&Inline::plain(line))).sum(),
            })
            .sum()
    }

    /// The anchor of every heading, wherever it is, in reading order.
    pub fn anchors(&self) -> impl Iterator<Item = &Anchor> {
        self.all().filter_map(|block| match block {
            Block::Heading { anchor, .. } => Some(anchor),
            _ => None,
        })
    }

    /// The plain text of the heading with this anchor.
    #[must_use]
    pub fn heading(&self, wanted: &Anchor) -> Option<String> {
        self.all().find_map(|block| match block {
            Block::Heading { anchor, text, .. } if anchor == wanted => Some(Inline::plain(text)),
            _ => None,
        })
    }

    /// The plain text of its first paragraph that says something beside its pictures, on one line.
    #[must_use]
    pub fn summary(&self) -> Option<String> {
        self.blocks.iter().find_map(|block| match block {
            Block::Paragraph(inlines) if Inline::says(inlines) => {
                Some(Inline::plain(inlines).split_whitespace().collect::<Vec<_>>().join(" "))
            }
            _ => None,
        })
    }
}
