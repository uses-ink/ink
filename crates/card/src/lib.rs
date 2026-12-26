//! The pictures shown beside a link to a page that has none: its title, in its look.

mod board;
mod drawn;
mod easel;
mod inks;
mod recipe;
mod words;

pub use drawn::Drawn;
pub use easel::{Easel, Figure, Lack};
pub use recipe::Sheet;
pub use words::Setter;
