//! The `ink` command: build, check and preview a folder as a site, on your own machine.

mod command;
// Only the commands a server runs are ever kept to folders.
#[cfg(unix)]
mod confine;
mod error;
mod finding;
mod line;
mod publish;
mod reply;
mod told;
mod watch;

#[cfg(unix)]
pub use command::Work;
pub use command::{Ink, ship};
pub use error::Error;
pub use line::Line;

/// A failure of a command, drawn: the lists of ink's own errors that can be in one.
pub type Failure<'a> = show::Failure<'a, (Error, site::Error, disk::Error, store::Error)>;
