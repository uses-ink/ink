//! ink as a service: writers send folders over ssh, and each folder is a site at `<handle>.<domain>`.

mod crowd;
mod deed;
mod door;
mod error;
mod front;
mod github;
mod kept;
mod keys;
mod layout;
mod pairs;
mod press;
mod reads;
mod ssh;
mod took;
mod web;
mod writers;

pub use deed::Deed;
pub use door::{Door, Shut, Standing, Terms};
pub use error::{Error, Mistake};
pub use front::{Book, Dns, Found, Fronts, Issue, Lost, Proof, Rules, Served, State, System, Tie, Turned};
pub use github::Github;
pub use kept::All;
pub use keys::{Account, Keys};
pub use layout::{Claim, Full, Layout, Outlook};
pub use press::{Press, Program, Share, Worker};
#[cfg(feature = "fuzz")]
pub use ssh::fuzz;
pub use ssh::{Pace, Ssh};
pub use web::{Allowance, Hall, Web};
pub use writers::{Export, Gone, Invite, Return, Seen, Writer, Writers};
