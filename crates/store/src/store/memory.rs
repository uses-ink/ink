use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::Store;
use crate::error::Error;
use crate::key::Key;

/// A store in memory, for tests; nothing outlives it and nothing leaves it.
#[derive(Debug, Default)]
pub struct Memory(Mutex<BTreeMap<Key, Arc<[u8]>>>);

impl Store for Memory {
    fn get(&self, key: &Key) -> exn::Result<Option<Arc<[u8]>>, Error> {
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).get(key).cloned())
    }

    fn put(&self, key: &Key, bytes: &[u8]) -> exn::Result<(), Error> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).insert(*key, bytes.into());
        Ok(())
    }
}
