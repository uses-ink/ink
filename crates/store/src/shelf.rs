use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::error::Error;
use crate::key::{Key, Space};
use crate::recipe::Recipe;
use crate::store::{Memory, Store};

/// One space of a store, as a build uses it. A store that fails never fails a build: the bytes are made
/// again, and [`Shelf::troubles`] says why. Clones share the store.
#[derive(Debug)]
pub struct Shelf<S = Memory> {
    open: Arc<Open<S>>,
}

#[derive(Debug)]
struct Open<S> {
    store: S,
    space: Space,
    made: AtomicU64,
    troubles: Mutex<Vec<exn::Exn<Error>>>,
}

impl<S> Clone for Shelf<S> {
    fn clone(&self) -> Self {
        Self { open: self.open.clone() }
    }
}

impl Default for Shelf {
    fn default() -> Self {
        Self::new(Memory::default(), Space::Public)
    }
}

impl<S> Shelf<S> {
    /// The part of `store` that holds `space`.
    #[must_use]
    pub fn new(store: S, space: Space) -> Self {
        let open = Open { store, space, made: AtomicU64::new(0), troubles: Mutex::default() };
        Self { open: Arc::new(open) }
    }

    /// The store itself.
    #[must_use]
    pub fn store(&self) -> &S {
        &self.open.store
    }

    /// How many objects were made because the store had none.
    #[must_use]
    pub fn made(&self) -> u64 {
        self.open.made.load(Ordering::Relaxed)
    }

    /// What went wrong since the last call.
    #[must_use]
    pub fn troubles(&self) -> Vec<exn::Exn<Error>> {
        std::mem::take(&mut *self.open.troubles.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn trouble(&self, error: exn::Exn<Error>) {
        self.open.troubles.lock().unwrap_or_else(PoisonError::into_inner).push(error);
    }
}

impl<S: Store> Shelf<S> {
    /// What `recipe` makes, if it was made before.
    pub fn find(&self, recipe: &impl Recipe) -> Option<Arc<[u8]>> {
        self.open.store.get(&Key::of(&self.open.space, recipe)).unwrap_or_else(|error| {
            self.trouble(error);
            None
        })
    }

    /// Keeps what `recipe` made, for the next build.
    pub fn keep(&self, recipe: &impl Recipe, bytes: Vec<u8>) -> Arc<[u8]> {
        self.open.made.fetch_add(1, Ordering::Relaxed);
        if let Err(error) = self.open.store.put(&Key::of(&self.open.space, recipe), &bytes) {
            self.trouble(error);
        }
        bytes.into()
    }

    /// What `recipe` makes: found, or made by `make` and kept.
    ///
    /// # Errors
    /// Only what `make` returns.
    pub fn fetch<E>(&self, recipe: &impl Recipe, make: impl FnOnce() -> Result<Vec<u8>, E>) -> Result<Arc<[u8]>, E> {
        match self.find(recipe) {
            Some(bytes) => Ok(bytes),
            None => Ok(self.keep(recipe, make()?)),
        }
    }
}
