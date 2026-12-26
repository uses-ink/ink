mod callout;
mod cited;
mod edits;
mod levels;
mod lines;
mod links;
mod mark;
mod markup;
mod tag;
mod turn;

use model::Path;

pub use cited::Cited;
pub use mark::{Mark, Turned};
use markup::{Around, Near};
pub use markup::{said, tokens};
pub use tag::Tag;
pub use turn::{Code, Turn};

use crate::engine::Program;
use crate::front::Front;
use crate::index::Index;

/// The text of a writing, as it is read by the program it was written for.
#[derive(Debug, Clone, Copy)]
pub struct Body<'a> {
    /// The program.
    pub program: &'static dyn Program,
    /// The file.
    pub path: &'a Path,
    /// What it says before its text.
    pub front: &'a Front,
    /// The text after the front matter.
    pub text: &'a str,
    /// Whether each line of it begins a new one on the page.
    pub broken: bool,
}

impl Body<'_> {
    /// How many quotes may be in one another.
    const DEEPEST: usize = 4;
    /// How many times longer markdown may be than the HTML it is made of: marks go on in each block and quotes in each line, so a
    /// few thousand tags in one another would fill any memory. What people write stays below twice.
    const MOST: usize = 8;
    /// How many times its own length of a text may be read again behind its marks.
    const AGAIN: usize = 64;

    /// The text for ink: marks only the other program reads become markdown, then HTML does, then links lead to where the files
    /// went. What has no counterpart stays as it is, for the report of a build to point at.
    pub fn own(self, index: &Index<'_>) -> Turned {
        let mut marked = mark::turned(self, Self::DEEPEST);
        let (text, hidden) = markup::turned(&callout::turned(&marked.text));
        marked.held.extend(hidden);
        let (text, loose) = links::turned(Body { text: &text, ..self }, index);
        Turned { text, loose, ..marked }
    }
}
