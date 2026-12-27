mod edit;
mod export;
mod gone;
mod join;
mod pass;
mod seen;
#[cfg(test)]
mod tests;
mod tree;
mod words;

use model::{Gate, Handle, Size};
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::error::Error;
use crate::kept::{All, Kept};
use crate::keys::{Account, Keys};
use crate::layout::Layout;

pub use edit::Since;
pub use export::Export;
pub use gone::{Gone, Return};
pub use pass::Pass;
pub use seen::Seen;
pub use words::{Code, Invite, WordsError};

/// Who has a site here, who let them in, and who may come: a tree, so that what one of them does is traced to whoever
/// asked them in.
#[derive(Debug, Clone)]
pub struct Writers {
    layout: Layout,
    keys: Keys,
}

/// What is known of a writer beside their keys.
#[serde_as]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Writer {
    /// Who let them in; nobody for one the host let in.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub from: Option<Handle>,
    /// The invites they were given, used ones too.
    pub invites: Vec<Invite>,
    /// Why they are here no more, when they are not: no key, no site, and the handle goes to nobody else.
    pub gone: Option<Gone>,
    /// The most their folder may hold, when the host gave them other than everyone has.
    pub room: Option<Size>,
}

/// An invite nobody has used.
#[serde_as]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Open {
    /// Who gives it; nobody for one of the host.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub from: Option<Handle>,
}

impl Writers {
    /// Names no writer gets: a service needs them, or a reader would take them for ink itself.
    const RESERVED: [&'static str; 38] = [
        "www",
        "api",
        "mail",
        "admin",
        "status",
        "ssh",
        "ftp",
        "sftp",
        "git",
        "blog",
        "docs",
        "help",
        "support",
        "abuse",
        "security",
        "ink",
        "uses",
        "root",
        "static",
        "cdn",
        "postmaster",
        "hostmaster",
        "webmaster",
        "noreply",
        "billing",
        "pay",
        "plan",
        "login",
        "smtp",
        "imap",
        "pop",
        "autodiscover",
        "autoconfig",
        "wpad",
        "ns1",
        "ns2",
        "mta-sts",
        Gate::JOIN,
    ];

    /// The writers kept in `layout`.
    #[must_use]
    pub fn new(layout: Layout) -> Self {
        Self { keys: Keys::new(layout.clone()), layout }
    }

    /// Their keys.
    pub(crate) fn keys(&self) -> &Keys {
        &self.keys
    }

    fn writer(&self, handle: &Handle) -> Kept<Writer> {
        Kept::at(self.layout.who(handle))
    }

    fn open(&self, invite: &Invite) -> Kept<Open> {
        Kept::secret(self.layout.invites(), &invite.to_string())
    }

    /// What is known of a writer; `None` when there is none of that name.
    ///
    /// # Errors
    /// When it cannot be read, or what they sent is there without it: nobody else is to get that with the name.
    pub fn find(&self, handle: &Handle) -> exn::Result<Option<Writer>, Error> {
        let writer = self.writer(handle).read()?;
        if writer.is_none() && self.layout.owns(handle) {
            exn::bail!(Error::Illegible { path: self.layout.who(handle) });
        }
        Ok(writer)
    }

    /// Every writer, by handle.
    ///
    /// # Errors
    /// When the folder they are in cannot be read.
    pub fn list(&self) -> exn::Result<All<(Handle, Writer)>, Error> {
        Ok(self.layout.everyone()?.each(|handle| Ok(self.find(&handle)?.map(|writer| (handle, writer)))))
    }

    /// Whether a name can be had.
    ///
    /// # Errors
    /// When it is reserved or someone's, or that cannot be read.
    pub fn free(&self, handle: &Handle) -> exn::Result<(), Error> {
        if Self::RESERVED.contains(&handle.as_str()) {
            exn::bail!(Error::Reserved { handle: handle.clone() });
        }
        if self.find(handle)?.is_some() {
            exn::bail!(Error::Named { handle: handle.clone() });
        }
        Ok(())
    }

    /// Gives one writer more room or less than everyone has, or with `None` the same again.
    ///
    /// # Errors
    /// When there is no such writer, or it cannot be written.
    pub fn allow(&self, handle: &Handle, room: Option<Size>) -> exn::Result<(), Error> {
        self.edit(handle, |writer| writer.room = room)
    }

    /// Lets a key in as a writer, new or not, without an invite: for the host.
    ///
    /// # Errors
    /// When someone has the key, or the handle is reserved or closed.
    pub fn admit(&self, account: &Account) -> exn::Result<(), Error> {
        let handle = &account.handle;
        // From the first look to the key: another for this name would else find a record that is taken back.
        let _hold = self.reserve(handle)?;
        match self.find(handle)? {
            Some(Writer { gone: Some(_), .. }) => exn::bail!(Error::Closed { handle: handle.clone() }),
            Some(_) => self.keys.add(account),
            None => {
                if let Err(error) = self.free(handle) {
                    self.layout.vacate(handle)?;
                    return Err(error);
                }
                // The key last, as in `join`: one without a writer would open the name to whoever takes it next.
                if !self.writer(handle).create(&Writer::default())? {
                    exn::bail!(Error::Named { handle: handle.clone() });
                }
                if let Err(error) = self.keys.add(account) {
                    self.unjoin(handle)?;
                    return Err(error);
                }
                Ok(())
            }
        }
    }
}
