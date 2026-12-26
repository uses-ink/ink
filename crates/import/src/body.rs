mod edits;
mod links;
mod mark;
mod tag;
mod turn;

use model::Path;

pub use mark::{Mark, Turned};
pub use tag::Tag;
pub use turn::Turn;

use crate::engine::Engine;
use crate::index::Index;

/// The text of a writing, as it is read by the program it was written for.
#[derive(Debug, Clone, Copy)]
pub struct Body<'a> {
    /// The program.
    pub engine: Engine,
    /// The file.
    pub path: &'a Path,
    /// The text after the front matter.
    pub text: &'a str,
}

impl Body<'_> {
    /// The text for ink: marks only the other program reads become markdown, then links lead to where the files went. What has
    /// no counterpart stays as it is, for the report of a build to point at.
    pub fn own(self, index: &Index<'_>) -> Turned {
        let Turned { text, plainer } = mark::turned(self.engine, self.text);
        Turned { text: links::turned(self.engine, self.path, &text, index), plainer }
    }
}
