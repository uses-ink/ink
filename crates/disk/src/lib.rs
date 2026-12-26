//! ink on a local disk: a folder read into a scan, a writer's folder as uploads change it, a built site written
//! to a folder.

mod dir;
mod error;
mod folder;
mod fresh;
mod inbox;
mod pack;
mod refusal;
mod tally;
/// Files that are there whole or not at all.
pub mod whole;

pub use dir::{Dir, Squeeze};
pub use error::Error;
pub use folder::Folder;
pub use fresh::Fresh;
pub use inbox::{Draft, Found, Held, Hold, Inbox, Places, Room, Step, Still};
pub use pack::{Boot, Item, Pack, Published, Sight, Span, Stretch};
pub use refusal::Refusal;
pub use tally::Tally;
