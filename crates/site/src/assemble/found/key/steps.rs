//! How many bytes a search has looked through, counted for the tests that hold it to one pass.

use std::cell::Cell;

thread_local! {
    static TAKEN: Cell<usize> = const { Cell::new(0) };
}

pub fn take(many: usize) {
    TAKEN.set(TAKEN.get() + many);
}

/// How many `search` takes.
pub fn of(search: impl FnOnce()) -> usize {
    TAKEN.set(0);
    search();
    TAKEN.get()
}
