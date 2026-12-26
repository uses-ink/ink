//! What ink says in a terminal, drawn one way for every binary: reports, failures and the colours of help.

mod bars;
mod columns;
mod excerpt;
mod failure;
pub mod glyph;
pub mod grid;
mod guy;
mod listing;
mod mark;
mod page;
mod screen;
mod style;
mod words;
mod wrap;

pub use bars::{Bars, Chart, Join};
pub use columns::Columns;
pub use failure::{Failure, Known};
pub use guy::Guy;
pub use listing::{Listing, Shown};
pub use page::{Page, Part, Set, Space, Text};
pub use screen::Screen;
pub use style::{HELP, Tone};
pub use words::{Line, Words};
pub use wrap::Stretch;
