//! What a problem says of what is wrong, beside plain numbers and names.

mod barred;
mod credential;
mod flaw;
mod foreign;
mod guess;
mod holder;
mod over;
mod reason;
mod unfed;

pub use barred::Barred;
pub use credential::{Credential, Maker};
pub use flaw::Flaw;
pub use foreign::Foreign;
pub use guess::Guess;
pub use holder::Holder;
pub use over::Over;
pub use reason::{Misfit, Reason};
pub use unfed::Unfed;
