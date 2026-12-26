mod change;
mod host;

use std::time::Duration;

use disk::{Hold, Lock};
use exn::ResultExt as _;
use jiff::Timestamp;
use model::{Front, Handle, Why};
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use super::{Book, State, Tie};
use crate::error::Error;
use crate::kept::{self, All, Kept};
use crate::layout::Layout;

/// Whose a served name is, as its file holds it.
#[serde_as]
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Whose(#[serde_as(as = "DisplayFromStr")] pub(crate) Handle);

/// What the server keeps of writers' domains: a [`Book`] for each writer, a file for each served name that says
/// whose it is, and one for each name the host blocked. The server and the host's commands both change it.
#[derive(Debug, Clone)]
pub struct Fronts {
    layout: Layout,
    lock: Lock,
}

impl Fronts {
    /// How long one tries to be the one who changes them, far over what a change takes.
    const WAIT: Lock = Lock::within(Duration::from_secs(2));

    /// Those kept in `layout`.
    #[must_use]
    pub fn new(layout: Layout) -> Self {
        Self { layout, lock: Self::WAIT }
    }

    /// The same, trying for no longer than `lock` says to be the one who changes them.
    #[must_use]
    pub fn waiting(mut self, lock: Lock) -> Self {
        self.lock = lock;
        self
    }

    fn kept(&self, handle: &Handle) -> Kept<Book> {
        Kept::at(self.layout.book(handle))
    }

    fn index(&self, name: &Front) -> Kept<Whose> {
        Kept::at(self.layout.names().join(name.as_str()))
    }

    /// What is kept of a writer's domains.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn book(&self, handle: &Handle) -> exn::Result<Book, Error> {
        Ok(self.kept(handle).read()?.unwrap_or_default())
    }

    /// What is kept of a writer's domains; `None` when that cannot be read, which is said to the log.
    pub(crate) fn known(&self, handle: &Handle) -> Option<Book> {
        self.book(handle).map_err(|error| Self::unread(handle, &error)).ok()
    }

    /// The name their site is [served](Self::served) at, or `None`, also when that cannot be read, which is said to
    /// the log.
    pub(crate) fn named(&self, handle: &Handle) -> Option<Front> {
        self.served(handle).map_err(|error| Self::unread(handle, &error)).ok().flatten()
    }

    fn unread(handle: &Handle, error: &exn::Exn<Error>) {
        tracing::error!(%handle, error = %Why::of(error), "what is kept of their domain cannot be read");
    }

    /// Who the file of a served name says it is.
    pub(super) fn holder(&self, name: &Front) -> exn::Result<Option<Handle>, Error> {
        Ok(self.index(name).read()?.map(|Whose(handle)| handle))
    }

    /// How many names are served.
    pub(super) fn held(&self) -> exn::Result<usize, Error> {
        Ok(kept::names::<Front>(&self.layout.names())?.len())
    }

    /// The name a writer's site is served at beside their handle, if one is.
    ///
    /// # Errors
    /// When that cannot be read.
    pub fn served(&self, handle: &Handle) -> exn::Result<Option<Front>, Error> {
        let Some(tie) = self.book(handle)?.tie.filter(|tie| tie.state == State::Live) else { return Ok(None) };
        let held = self.holder(&tie.name)?.as_ref() == Some(handle) && !self.blocked(&tie.name)?;
        Ok(held.then_some(tie.name))
    }

    /// Whose site is asked for at a name, and the name the asker is to be sent to when it is the other of a pair.
    ///
    /// # Errors
    /// When that cannot be read.
    pub fn whose(&self, name: &Front) -> exn::Result<Option<(Handle, Option<Front>)>, Error> {
        let Some(handle) = self.holder(name)? else { return Ok(None) };
        let Some(served) = self.served(&handle)? else { return Ok(None) };
        if served == *name {
            return Ok(Some((handle, None)));
        }
        let paired = self.book(&handle)?.tie.is_some_and(|tie| tie.twin);
        let twin = paired && served.twin().as_ref() == Some(name) && !self.blocked(name)?;
        Ok(twin.then_some((handle, Some(served))))
    }

    /// Every name a writer has or wishes for, and how it stands.
    ///
    /// # Errors
    /// When the folder they are in cannot be read.
    pub fn list(&self) -> exn::Result<All<(Handle, Tie)>, Error> {
        let books = self.writers()?.each(|handle| Ok(Some((self.book(&handle)?, handle))));
        let ties = books.there.into_iter().flat_map(|(book, handle)| {
            let ties = [book.tie, book.next].into_iter().flatten();
            ties.map(move |tie| (handle.clone(), tie))
        });
        Ok(All { there: ties.collect(), bad: books.bad })
    }

    /// Frees the names of those who are gone or have them no more: a backup that was read while somebody left holds the
    /// one without the other. For a start; a look that is proving a name is waited for, or its name would look like that.
    ///
    /// # Errors
    /// When the names cannot be read, or another keeps changing domains.
    pub fn free(&self) -> exn::Result<All<Front>, Error> {
        let mut freed = All::default();
        if kept::names::<Front>(&self.layout.names())?.is_empty() {
            return Ok(freed);
        }
        let _change = self.change()?;
        for name in kept::names::<Front>(&self.layout.names())? {
            freed.take(self.lost(&name).map(|lost| lost.then_some(name)));
        }
        Ok(freed)
    }

    /// Frees a name if nobody has it.
    fn lost(&self, name: &Front) -> exn::Result<bool, Error> {
        let Some(handle) = self.holder(name)? else { return Ok(false) };
        if self.book(&handle)?.serves(name) {
            return Ok(false);
        }
        self.index(name).delete()
    }

    /// Every writer there is, of whom something may be kept.
    ///
    /// # Errors
    /// When they cannot be read.
    pub(crate) fn writers(&self) -> exn::Result<All<Handle>, Error> {
        self.layout.everyone()
    }

    /// The names the host blocked.
    ///
    /// # Errors
    /// When they cannot be read.
    pub fn blocks(&self) -> exn::Result<Vec<String>, Error> {
        kept::names(&self.layout.blocked())
    }

    /// Whether the name, or one above it, is blocked.
    pub(crate) fn blocked(&self, name: &Front) -> exn::Result<bool, Error> {
        for name in name.up() {
            if Kept::<()>::at(self.layout.blocked().join(name)).exists()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Has a writer's site built again, which a running server does within a minute. One who has sent nothing has no
    /// site to build.
    pub(crate) fn due(&self, handle: &Handle, now: Timestamp) -> exn::Result<(), Error> {
        if self.layout.sent(handle) {
            Kept::at(self.layout.ahead(handle)).replace(&now)?;
        }
        Ok(())
    }

    /// Keeps others, in this process and out of it, from changing what is kept until the file is dropped.
    ///
    /// # Errors
    /// When it cannot be locked, or another has that for too long.
    pub(super) fn change(&self) -> exn::Result<Hold, Error> {
        change::hold(&self.layout, self.lock)
    }

    /// The same for async code, waited for on a thread that may block.
    pub(super) async fn turn(&self) -> exn::Result<Hold, Error> {
        let (fronts, path) = (self.clone(), self.layout.root().to_owned());
        tokio::task::spawn_blocking(move || fronts.change()).await.or_raise(|| Error::Keep { path })?
    }
}
