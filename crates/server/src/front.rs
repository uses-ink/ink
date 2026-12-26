//! Domains of writers' own: what is kept of them, how one is proven, and who Caddy may get a
//! certificate for.

mod ask;
mod book;
mod dns;
mod found;
mod proof;
mod record;
mod store;

pub use book::{Book, Served, State, Tie};
pub use dns::{Dns, Issue, Lost, System};
pub use found::Found;
pub use proof::{Proof, Rules, Turned};
pub use record::{Kind, Record};
pub use store::Fronts;
#[cfg(test)]
pub(crate) use store::Whose;
