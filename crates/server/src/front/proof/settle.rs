//! What is kept of a name, once it was looked at.

use std::sync::PoisonError;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use model::{Front, Handle};

use super::Proof;
use crate::error::Error;
use crate::front::{Found, Served, State};

impl Proof {
    /// Over which the new names of a writer are counted.
    const WEEK: Duration = Duration::from_hours(7 * 24);

    pub(super) fn settle(&self, handle: &Handle, name: &Front, found: Found) -> exn::Result<Vec<Handle>, Error> {
        let _change = self.change.lock().unwrap_or_else(PoisonError::into_inner);
        let now = self.now();
        // The writer may have asked for another meanwhile.
        let mut book = self.fronts.book(handle)?;
        let Some(mut tie) = book.tie.clone().filter(|tie| tie.name == *name) else { return Ok(Vec::new()) };
        let before = self.fronts.served(handle)?;
        let mut changed = Vec::new();
        match found {
            Found::Theirs => {
                if let Some(no) = self.room(&book.served, name, tie.state, now)? {
                    tie.found = Some(no);
                } else {
                    changed.extend(self.take(handle, name, &mut book.served, now)?);
                    (tie.state, tie.wrong, tie.found, tie.since) = (State::Live, None, None, now);
                }
            }
            // Nothing is known, so nothing changes.
            Found::Silent => {
                if tie.state != State::Live {
                    tie.found = Some(Found::Silent);
                }
            }
            found => {
                let wrong = *tie.wrong.get_or_insert(now);
                tie.found = Some(found);
                if tie.state == State::Live && Self::past(wrong, self.rules.patience, now) {
                    tracing::info!(%handle, %name, "a domain went quiet");
                    tie.state = State::Quiet;
                    self.fronts.let_go(name, handle)?;
                }
            }
        }
        book.served.retain(|served| !Self::past(served.at, Self::WEEK, now));
        let over = tie.idle().is_some_and(|since| Self::past(since, self.rules.grace, now));
        book.tie = (!over).then_some(tie);
        self.fronts.keep(handle, &book)?;
        if before != self.fronts.served(handle)? {
            changed.push(handle.clone());
        }
        for handle in &changed {
            self.fronts.due(handle, now)?;
        }
        Ok(changed)
    }

    /// Gives a proven name to its writer, and says who had it: their CNAME leads here now, so the other has no proof
    /// any more.
    fn take(
        &self,
        handle: &Handle,
        name: &Front,
        served: &mut Vec<Served>,
        now: Timestamp,
    ) -> exn::Result<Option<Handle>, Error> {
        let other = self.fronts.holder(name)?.filter(|other| other != handle);
        if let Some(other) = &other {
            self.quiet(other, now, Found::Another(handle.clone()))?;
        }
        self.fronts.hold(name, handle)?;
        if !served.iter().any(|served| served.name == *name) {
            served.push(Served { name: name.clone(), at: now });
        }
        Ok(other)
    }

    /// Why a name that is proven cannot be served all the same.
    fn room(&self, served: &[Served], name: &Front, state: State, now: Timestamp) -> exn::Result<Option<Found>, Error> {
        if state == State::Live {
            return Ok(None);
        }
        let lately = served.iter().filter(|served| !Self::past(served.at, Self::WEEK, now));
        let new = !served.iter().any(|served| served.name == *name);
        if new && lately.count() >= self.rules.weekly {
            return Ok(Some(Found::Often));
        }
        let mine = self.fronts.holder(name)?.is_some();
        Ok((!mine && self.fronts.held()? >= self.rules.most).then_some(Found::Full))
    }

    fn quiet(&self, handle: &Handle, now: Timestamp, found: Found) -> exn::Result<(), Error> {
        let mut book = self.fronts.book(handle)?;
        if let Some(tie) = &mut book.tie {
            (tie.state, tie.wrong, tie.found) = (State::Quiet, Some(now), Some(found));
            self.fronts.keep(handle, &book)?;
        }
        Ok(())
    }

    /// Whether `long` has passed since then.
    fn past(then: Timestamp, long: Duration, now: Timestamp) -> bool {
        SignedDuration::try_from(long).is_ok_and(|long| now.duration_since(then) >= long)
    }
}
