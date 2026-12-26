use jiff::Timestamp;
use model::{Front, Handle};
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
}

impl Fronts {
    /// Those kept in `layout`.
    #[must_use]
    pub fn new(layout: Layout) -> Self {
        Self { layout }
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

    /// Keeps it.
    pub(super) fn keep(&self, handle: &Handle, book: &Book) -> exn::Result<(), Error> {
        if *book == Book::default() {
            return self.kept(handle).delete().map(drop);
        }
        self.kept(handle).replace(book)
    }

    /// Who the file of a served name says it is.
    pub(super) fn holder(&self, name: &Front) -> exn::Result<Option<Handle>, Error> {
        Ok(self.index(name).read()?.map(|Whose(handle)| handle))
    }

    pub(super) fn hold(&self, name: &Front, handle: &Handle) -> exn::Result<(), Error> {
        self.index(name).replace(&Whose(handle.clone()))
    }

    /// Takes the file of a name away if it is this writer's.
    pub(super) fn let_go(&self, name: &Front, handle: &Handle) -> exn::Result<(), Error> {
        if self.holder(name)?.as_ref() == Some(handle) {
            self.index(name).delete()?;
        }
        Ok(())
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

    /// Whose site is served at a name.
    ///
    /// # Errors
    /// When that cannot be read.
    pub fn whose(&self, name: &Front) -> exn::Result<Option<Handle>, Error> {
        let Some(handle) = self.holder(name)? else { return Ok(None) };
        Ok((self.served(&handle)?.as_ref() == Some(name)).then_some(handle))
    }

    /// Every writer who has asked for a name, and how it stands.
    ///
    /// # Errors
    /// When the folder they are in cannot be read.
    pub fn list(&self) -> exn::Result<All<(Handle, Tie)>, Error> {
        Ok(self.layout.everyone()?.each(|handle| Ok(self.book(&handle)?.tie.map(|tie| (handle, tie)))))
    }

    /// Frees the names of those who are gone or have them no more: a backup that was read while somebody left holds the
    /// one without the other. For a start, before anyone can be given a name.
    ///
    /// # Errors
    /// When the names cannot be read.
    pub fn free(&self) -> exn::Result<All<Front>, Error> {
        let mut freed = All::default();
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

    /// Forgets all there is of a writer's domains; the name that was served.
    ///
    /// # Errors
    /// When something cannot be deleted.
    pub fn release(&self, handle: &Handle) -> exn::Result<Option<Front>, Error> {
        let name = self.book(handle)?.tie.map(|tie| tie.name);
        if let Some(name) = &name {
            self.let_go(name, handle)?;
        }
        self.kept(handle).delete()?;
        Ok(name)
    }

    /// Takes a writer's name away, and keeps what was served for the count of the week.
    pub(super) fn drop_tie(&self, handle: &Handle) -> exn::Result<Option<Tie>, Error> {
        let mut book = self.book(handle)?;
        let tie = book.tie.take();
        if let Some(tie) = &tie {
            self.let_go(&tie.name, handle)?;
            self.keep(handle, &book)?;
        }
        Ok(tie)
    }

    /// Takes a name from whoever has or wishes for it, and has their sites built again: for the host.
    ///
    /// # Errors
    /// When something cannot be read or written.
    pub fn remove(&self, name: &str, now: Timestamp) -> exn::Result<Vec<Handle>, Error> {
        self.take(|tie| tie == name, now)
    }

    /// Never serves a name, nor any under it, and takes it from whoever has it.
    ///
    /// # Errors
    /// When something cannot be read or written.
    pub fn block(&self, name: &str, now: Timestamp) -> exn::Result<Vec<Handle>, Error> {
        Kept::at(self.layout.blocked().join(name)).create(&())?;
        let under = |tie: &str| tie == name || tie.strip_suffix(name).is_some_and(|rest| rest.ends_with('.'));
        self.take(under, now)
    }

    fn take(&self, which: impl Fn(&str) -> bool, now: Timestamp) -> exn::Result<Vec<Handle>, Error> {
        let mut taken = All::default();
        let All { there, bad } = self.list()?;
        taken.bad = bad;
        for (handle, tie) in there {
            if which(tie.name.as_str()) {
                self.drop_tie(&handle)?;
                self.due(&handle, now)?;
                taken.there.push(handle);
            }
        }
        // From everyone else it is taken; of one who cannot be read it is not known.
        taken.whole()
    }

    /// Lifts a block; `false` when there was none.
    ///
    /// # Errors
    /// When it cannot be deleted.
    pub fn unblock(&self, name: &str) -> exn::Result<bool, Error> {
        Kept::<()>::at(self.layout.blocked().join(name)).delete()
    }

    /// The names the host blocked.
    ///
    /// # Errors
    /// When they cannot be read.
    pub fn blocks(&self) -> exn::Result<Vec<String>, Error> {
        kept::names(&self.layout.blocked())
    }

    /// Whether the name, or one above it, is blocked.
    pub(super) fn blocked(&self, name: &Front) -> exn::Result<bool, Error> {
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
}
