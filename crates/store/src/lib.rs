//! A content-addressed store for bytes that are slow to make: smaller copies of pictures. A key
//! is a hash of everything that decides the bytes, so a hit is always right and a miss only costs time.

mod error;
mod key;
mod recipe;
mod shelf;
mod store;

pub use error::Error;
pub use key::{Key, Space};
pub use recipe::{Avif, Encoders, Feed, Jpeg, Mean, Recipe, Unread};
pub use shelf::Shelf;
pub use store::{Disk, Memory, Store, Swept};
