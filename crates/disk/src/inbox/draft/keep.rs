//! What makes a draft the file it was to be.

use std::sync::Arc;

use exn::ResultExt;
use model::Place;

use super::{Draft, Inbox};
use crate::error::Error;
use crate::inbox::Held;

impl Draft {
    /// Puts it in its place, over a file already there. Folders above it that are missing are made.
    ///
    /// # Errors
    /// When a folder is there, or something is in the way of one above it.
    pub fn keep(self) -> exn::Result<(), Error> {
        self.sync()?;
        self.place()
    }

    /// [`keep`](Self::keep) of each, with the disk asked for the bytes of all of them at once, which takes it little
    /// longer than for one. What each came to, in their order.
    #[must_use]
    pub fn keep_all(drafts: Vec<Self>) -> Vec<exn::Result<(), Error>> {
        let synced: Vec<_> = std::thread::scope(|scope| {
            let each: Vec<_> = drafts.iter().map(|draft| scope.spawn(|| draft.sync())).collect();
            each.into_iter().map(|one| one.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))).collect()
        });
        drafts.into_iter().zip(synced).map(|(draft, synced)| synced.and_then(|()| draft.place())).collect()
    }

    /// Or a power cut could leave its name on nothing.
    fn sync(&self) -> exn::Result<(), Error> {
        self.file.sync_all().or_raise(|| self.failed())
    }

    /// Gives it its name, which is on the disk only once the inbox is settled.
    fn place(mut self) -> exn::Result<(), Error> {
        let inbox = Arc::clone(&self.inbox);
        let mut held = inbox.lock();
        self.done_waiting();
        let there = match inbox.find(&Place::At(self.path.clone())) {
            Err(error) if matches!(*error, Error::Missing { .. }) => None,
            found => Some(found?),
        };
        if there.is_some_and(|there| there.folder) {
            exn::bail!(Error::Folder { path: self.path.as_str().into() });
        }
        if there.is_some_and(|there| there.bytes == self.bytes) && self.same()? {
            // Nothing changed, so there is nothing to undo. It counts as sent again to a client that goes by its date.
            let sent = self.file.metadata().and_then(|file| file.modified()).or_raise(|| self.failed())?;
            let kept = inbox.read(&self.path)?;
            // Dropped, it gives back its room.
            drop(held);
            return kept.set_modified(sent).or_raise(|| self.failed());
        }
        // Whatever was let in free or before an undo, what the folder holds once this is in it has to fit. What is still
        // being sent is judged when it is kept.
        let old = there.map(|there| there.bytes);
        if old.is_none_or(|old| old < self.bytes) {
            let sent = *inbox.sent();
            let files = held.files.saturating_sub(sent.files);
            let bytes = held.bytes.saturating_sub(sent.bytes + old.unwrap_or_default());
            Held { files, bytes }.admit(inbox.room(), usize::from(old.is_none()), self.bytes)?;
        }
        inbox.change(&self.path)?;
        inbox.chain(&mut held, self.path.parent())?;
        if let Some(name) = &self.name {
            let moved = inbox.drafts.rename(name, &inbox.files(), self.path.as_str());
            moved.map_err(|error| Inbox::unwritten(&self.path, error))?;
        }
        self.name = None;
        inbox.sent().release(self.bytes);
        if let Some(there) = there {
            held.release(there.bytes);
        }
        Ok(())
    }
}
