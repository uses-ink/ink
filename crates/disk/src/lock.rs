//! Locks on files and folders that nobody waits for without end: a program that is stopped keeps what it holds.

use std::fs::{File, TryLockError};
use std::io;
use std::time::Duration;

/// How long a lock is waited for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lock {
    /// The most anyone waits for it.
    pub most: Duration,
}

/// A lock that is held until this is dropped.
#[derive(Debug)]
pub struct Hold(#[expect(dead_code, reason = "held for its lock")] File);

/// Why a lock was not taken.
#[derive(Debug, thiserror::Error)]
pub enum Unheld {
    /// Somebody else held it for all of the time there was.
    #[error("somebody else holds the lock")]
    Taken,
    /// The file system did not say.
    #[error(transparent)]
    Failed(#[from] io::Error),
}

impl Lock {
    const STEP: Duration = Duration::from_millis(10);

    /// One that is waited for no longer than `most`.
    #[must_use]
    pub const fn within(most: Duration) -> Self {
        Self { most }
    }

    /// Takes a file or a folder, opened by the caller, for one alone. Blocks the thread while it waits.
    ///
    /// # Errors
    /// When somebody else still has it after [`Self::most`], or it cannot be locked.
    pub fn alone(self, file: File) -> Result<Hold, Unheld> {
        self.wait(file, File::try_lock)
    }

    /// The same, beside others who take it this way, and apart from whoever has it alone.
    ///
    /// # Errors
    /// As [`Self::alone`].
    pub fn beside(self, file: File) -> Result<Hold, Unheld> {
        self.wait(file, File::try_lock_shared)
    }

    fn wait(self, file: File, take: fn(&File) -> Result<(), TryLockError>) -> Result<Hold, Unheld> {
        let mut left = self.most;
        loop {
            match take(&file) {
                Ok(()) => return Ok(Hold(file)),
                Err(TryLockError::Error(error)) => return Err(error.into()),
                Err(TryLockError::WouldBlock) if left.is_zero() => return Err(Unheld::Taken),
                Err(TryLockError::WouldBlock) => {
                    let step = left.min(Self::STEP);
                    std::thread::sleep(step);
                    left -= step;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
