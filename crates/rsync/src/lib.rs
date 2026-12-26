//! The end of rsync that takes files, protocols 27 to 31, into a writer's folder.
//!
//! Written after rsync's own source and the receiver of pico.sh. Only what an upload needs is here: an option ink
//! cannot honour is refused by its name, never passed over.

mod block;
mod error;
mod intake;
mod list;
mod note;
mod order;
mod rule;
mod run;
mod sum;
mod target;
mod terms;
mod token;
mod wire;

pub use error::Error;
pub use intake::{Intake, Limits, Outcome};
pub use note::Note;
