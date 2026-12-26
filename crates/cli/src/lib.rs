//! The `ink` command: build, check and preview a folder as a site, on your own machine.

mod command;
mod confine;
mod error;
mod finding;
mod line;
mod publish;
mod reply;
mod told;
mod watch;

pub use command::{Ink, Work};
pub use error::Error;
pub use line::Line;

/// A failure of a command, drawn: the lists of ink's own errors that can be in one.
pub type Failure<'a> = show::Failure<'a, (Error, site::Error, disk::Error, store::Error)>;
