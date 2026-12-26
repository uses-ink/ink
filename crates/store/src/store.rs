mod disk;
mod memory;
#[cfg(test)]
mod tests;

use std::sync::Arc;

pub use disk::{Disk, Swept};
pub use memory::Memory;

use crate::error::Error;
use crate::key::Key;

/// Where objects are kept: on disk for `ink` and the server, in memory for tests. Builds use one through a
/// [`Shelf`](crate::Shelf), which goes on without it when it fails.
pub trait Store: Send + Sync {
    /// The object at `key`, if the store holds it.
    ///
    /// # Errors
    /// When it holds one it cannot read, or one that is damaged.
    fn get(&self, key: &Key) -> exn::Result<Option<Arc<[u8]>>, Error>;

    /// Keeps an object.
    ///
    /// # Errors
    /// When it cannot be kept.
    fn put(&self, key: &Key, bytes: &[u8]) -> exn::Result<(), Error>;
}
