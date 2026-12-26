use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::task::{Context, Poll};

use super::{Reader, Readers};
use crate::crowd::Place;

/// A connection's room among those open; given back when dropped.
#[derive(Debug)]
pub struct Seat {
    pub(super) readers: Arc<Readers>,
    pub(super) id: u64,
    pub(super) reader: Arc<Reader>,
}

/// An answer under way; dropped once all of it was handed over to be sent.
#[derive(Debug)]
pub struct Answer(Arc<Reader>);

impl Seat {
    /// Someone from there asks for something over it; `None` when there is no room for them.
    pub fn ask(&self, from: Place) -> Option<Answer> {
        let mut here = self.readers.here();
        // The answer before may be on its way still, when its reader asked again without waiting for it.
        let before = here.over(self.id);
        self.reader.said.store(false, Ordering::Relaxed);
        self.reader.held.store(false, Ordering::Release);
        if !self.readers.room(&mut here, from) {
            here.idle.extend(before.map(|reader| (self.id, reader)));
            return None;
        }
        // It is in neither when it was closed for another just now, and then ends by itself.
        if let Some(reader) = here.idle.remove(&self.id).or(before) {
            here.answered.insert(self.id, (from, reader));
            *here.each.entry(from).or_default() += 1;
        }
        Some(Answer(Arc::clone(&self.reader)))
    }

    /// Notes that something went over the connection just now.
    pub fn moved(&self) {
        self.reader.moved.store(self.readers.now(), Ordering::Relaxed);
    }

    /// Notes that nothing is left here of what was handed over.
    pub fn sent(&self) {
        if self.reader.held.swap(false, Ordering::AcqRel) {
            self.reader.next.wake();
        }
        if self.reader.said.swap(false, Ordering::Relaxed) {
            let mut here = self.readers.here();
            let done = here.over(self.id);
            here.idle.extend(done.map(|reader| (self.id, reader)));
        }
    }

    /// Ready once the seat is another's.
    pub fn poll_gone(&self, cx: &Context<'_>) -> Poll<()> {
        self.reader.task.register(cx.waker());
        if self.reader.gone.load(Ordering::Acquire) { Poll::Ready(()) } else { Poll::Pending }
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        let mut here = self.readers.here();
        if here.idle.remove(&self.id).is_none() {
            here.over(self.id);
        }
    }
}

impl Answer {
    /// Notes that some more of it was handed over.
    pub fn hold(&self) {
        self.0.held.store(true, Ordering::Release);
    }

    /// Ready once nothing of it is left here, so that whoever reads slowly has no more of it wait for them than one piece.
    pub fn poll_next(&self, cx: &Context<'_>) -> Poll<()> {
        self.0.next.register(cx.waker());
        if self.0.held.load(Ordering::Acquire) { Poll::Pending } else { Poll::Ready(()) }
    }
}

impl Drop for Answer {
    fn drop(&mut self) {
        self.0.said.store(true, Ordering::Relaxed);
    }
}
