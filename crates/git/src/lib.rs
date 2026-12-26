//! The end of a `git push` that takes it, into a writer's folder.
//!
//! What a stranger packed is read in two halves. [`Unpack`] runs in a process of its own, checks the pack and says
//! step by step what the commit holds; [`Intake`] talks to the client, and puts those steps in the folder through the
//! same inbox as every other upload. gitoxide reads packs, objects and refs; it takes no pushes, so that is here.

mod error;
mod intake;
mod line;
mod note;
mod push;
mod repo;
mod step;
mod unpack;

pub use error::{Error, Refusal};
pub use intake::{Intake, Limits};
pub use note::{Left, Note};
pub use repo::Repo;
pub use unpack::Unpack;

/// The only hash ink knows: a client has to be told before it says which it uses.
const HASH: gix_hash::Kind = gix_hash::Kind::Sha1;
