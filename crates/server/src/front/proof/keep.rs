//! How many names a writer and the server may have, and how long one is kept.

use disk::Hold;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use model::{Front, Handle};

use super::Proof;
use crate::error::Error;
use crate::front::{Found, Served, State, Tie};

impl Proof {
    /// Over which the new names of a writer are counted.
    pub(super) const WEEK: Duration = Duration::from_hours(7 * 24);

    /// Why a name that is proven cannot be served all the same.
    pub(super) fn room(&self, served: &[Served], name: &Front, now: Timestamp) -> exn::Result<Option<Found>, Error> {
        let lately = served.iter().filter(|served| !Self::past(served.at, Self::WEEK, now));
        let new = !served.iter().any(|served| served.name == *name);
        if new && lately.count() >= self.rules.weekly {
            return Ok(Some(Found::Often));
        }
        let held = self.fronts.holder(name)?.is_some();
        Ok((!held && self.fronts.held()? >= self.rules.most).then_some(Found::Full))
    }

    /// Takes a name from the writer who had it, whose site is no longer served there.
    pub(super) fn lose(&self, handle: &Handle, name: &Front, to: &Handle, now: Timestamp) -> exn::Result<(), Error> {
        let mut book = self.fronts.book(handle)?;
        let Some(tie) = &mut book.tie else { return Ok(()) };
        if tie.name == *name {
            // Its twin goes with it, or it would be held and counted with nothing to show.
            self.fronts.drop_names(handle, tie)?;
            tie.twin = false;
            (tie.state, tie.wrong, tie.found) = (State::Quiet, Some(now), Some(Found::Another(to.clone())));
        } else if tie.name.twin().as_ref() == Some(name) {
            tie.twin = false;
        } else {
            return Ok(());
        }
        self.fronts.keep(handle, &book)
    }

    /// Lets go of what was not served for too long.
    pub(super) fn expire(&self, _change: &Hold, handle: &Handle) -> exn::Result<(), Error> {
        let now = self.now();
        let mut book = self.fronts.book(handle)?;
        let before = book.clone();
        let over = |tie: &Tie| tie.idle().is_some_and(|since| Self::past(since, self.rules.grace, now));
        book.tie = book.tie.filter(|tie| !over(tie));
        book.next = book.next.filter(|tie| !over(tie));
        if book.tie.is_none() {
            book.tie = book.next.take();
        }
        book.served.retain(|served| !Self::past(served.at, Self::WEEK, now));
        if book != before {
            self.fronts.keep(handle, &book)?;
        }
        Ok(())
    }

    /// Whether `long` has passed since then.
    pub(super) fn past(then: Timestamp, long: Duration, now: Timestamp) -> bool {
        SignedDuration::try_from(long).is_ok_and(|long| now.duration_since(then) >= long)
    }
}
