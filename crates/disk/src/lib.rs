//! ink on a local disk: a folder read into a scan, a writer's folder as uploads change it, a built site written
//! to a folder.

mod dir;
mod error;
mod folder;
mod fresh;
// A writer's folder and the pages of a server, which runs on unix.
#[cfg(unix)]
mod inbox;
mod listed;
#[cfg(unix)]
mod lock;
#[cfg(unix)]
mod pack;
#[cfg(unix)]
mod raze;
mod refusal;
mod snapshot;
mod tally;
/// Files that are there whole or not at all.
pub mod whole;
#[cfg(unix)]
mod wrapped;

pub use dir::{Dir, Squeeze};
pub use error::Error;
pub use folder::Folder;
pub use fresh::Fresh;
#[cfg(unix)]
pub use inbox::{Draft, Found, Held, Inbox, Places, Room, Step, Still};
#[cfg(unix)]
pub use lock::{Hold, Lock, Unheld};
#[cfg(unix)]
pub use pack::{Boot, Item, Pack, Published, Shelved, Sight, Span, Stretch};
#[cfg(unix)]
pub use raze::raze;
pub use refusal::Refusal;
pub use snapshot::Snapshot;
pub use tally::Tally;
