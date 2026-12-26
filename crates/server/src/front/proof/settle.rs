//! What is kept of a name, once it was looked at.

use disk::Hold;

use jiff::Timestamp;
use model::{Front, Handle};

use super::Proof;
use crate::error::Error;
use crate::front::{Book, Found, Served, State, Tie};

impl Proof {
    pub(super) fn settle(
        &self,
        // Held while what is kept changes.
        _change: &Hold,
        handle: &Handle,
        name: &Front,
        found: Found,
        twin: Option<Found>,
    ) -> exn::Result<Vec<Handle>, Error> {
        // Closed, or gone, since the look began: nothing of theirs is put back.
        if self.fronts.gone(handle)? {
            self.fronts.forget(handle)?;
            return Ok(Vec::new());
        }
        let now = self.now();
        // The writer, or the host, may have changed it meanwhile.
        let mut book = self.fronts.book(handle)?;
        let before = self.fronts.served(handle)?;
        let mut changed = Vec::new();
        let mut moved = false;
        if book.next.as_ref().is_some_and(|next| next.name == *name && next.state != State::Taken) {
            changed.extend(self.wished(handle, &mut book, found.clone(), now)?);
            moved = book.next.is_none();
        }
        let served = &mut book.served;
        if let Some(tie) = book.tie.as_mut().filter(|tie| tie.name == *name && tie.state != State::Taken) {
            // One that just took another's place was settled with that.
            if !moved {
                changed.extend(self.held(handle, tie, served, found, now)?);
            }
            if let Some(found) = twin {
                changed.extend(self.paired(handle, tie, served, &found, now)?);
            }
        }
        self.fronts.keep(handle, &book)?;
        if before != self.fronts.served(handle)? {
            changed.push(handle.clone());
        }
        for handle in &changed {
            self.fronts.due(handle, now)?;
        }
        Ok(changed)
    }

    /// What is kept of the name a writer wishes for beside the one they have, after a look. Once proven it takes the
    /// place of that one.
    fn wished(
        &self,
        handle: &Handle,
        book: &mut Book,
        found: Found,
        now: Timestamp,
    ) -> exn::Result<Option<Handle>, Error> {
        let Some(mut next) = book.next.take() else { return Ok(None) };
        if found == Found::Off {
            next.rest(now);
            book.next = Some(next);
            return Ok(None);
        }
        next.wake(now);
        let no = match found {
            Found::Theirs => self.room(&book.served, &next.name, now)?,
            found => Some(found),
        };
        if no.is_some() {
            next.found = no;
            book.next = Some(next);
            return Ok(None);
        }
        if let Some(old) = &book.tie {
            self.fronts.drop_names(handle, old)?;
        }
        let other = self.give(handle, &next.name, &mut book.served, now)?;
        (next.state, next.found, next.since) = (State::Live, None, now);
        book.tie = Some(next);
        Ok(other)
    }

    /// What is kept of the name a writer has or waits for, after a look.
    fn held(
        &self,
        handle: &Handle,
        tie: &mut Tie,
        served: &mut Vec<Served>,
        found: Found,
        now: Timestamp,
    ) -> exn::Result<Option<Handle>, Error> {
        if found != Found::Off {
            tie.wake(now);
        }
        match found {
            Found::Off => {
                self.fronts.drop_names(handle, tie)?;
                tie.rest(now);
            }
            Found::Theirs => {
                if tie.state != State::Live
                    && let Some(no) = self.room(served, &tie.name, now)?
                {
                    tie.found = Some(no);
                    return Ok(None);
                }
                if tie.state != State::Live {
                    tie.since = now;
                }
                (tie.state, tie.wrong, tie.found) = (State::Live, None, None);
                return self.give(handle, &tie.name, served, now);
            }
            // Nothing is known, so nothing changes.
            Found::Silent => {
                if tie.state != State::Live {
                    tie.found = Some(Found::Silent);
                }
            }
            found => {
                // A record that names another writer is no passing fault.
                let another = matches!(found, Found::Another(_));
                let wrong = *tie.wrong.get_or_insert(now);
                tie.found = Some(found);
                if tie.state == State::Live && (another || Self::past(wrong, self.rules.patience, now)) {
                    tracing::info!(%handle, name = %tie.name, "a domain went quiet");
                    self.fronts.drop_names(handle, tie)?;
                    (tie.state, tie.twin) = (State::Quiet, false);
                }
            }
        }
        Ok(None)
    }

    /// Keeps whether the other name of a pair is sent to the one that is served. It is only a way there, so it is
    /// dropped the moment its records say otherwise.
    fn paired(
        &self,
        handle: &Handle,
        tie: &mut Tie,
        served: &mut Vec<Served>,
        found: &Found,
        now: Timestamp,
    ) -> exn::Result<Option<Handle>, Error> {
        let Some(twin) = tie.name.twin() else { return Ok(None) };
        match found {
            Found::Theirs if tie.state == State::Live && self.room(served, &twin, now)?.is_none() => {
                tie.twin = true;
                self.give(handle, &twin, served, now)
            }
            Found::Silent => Ok(None),
            _ => {
                tie.twin = false;
                self.fronts.let_go(&twin, handle)?;
                Ok(None)
            }
        }
    }

    /// Gives a proven name to its writer, and says who had it: its records name them now, so the other has no proof
    /// any more.
    fn give(
        &self,
        handle: &Handle,
        name: &Front,
        served: &mut Vec<Served>,
        now: Timestamp,
    ) -> exn::Result<Option<Handle>, Error> {
        let other = self.fronts.holder(name)?.filter(|other| other != handle);
        if let Some(other) = &other {
            self.lose(other, name, handle, now)?;
        }
        self.fronts.hold(name, handle)?;
        served.retain(|served| !Self::past(served.at, Self::WEEK, now));
        if !served.iter().any(|served| served.name == *name) {
            served.push(Served { name: name.clone(), at: now });
        }
        Ok(other)
    }
}
