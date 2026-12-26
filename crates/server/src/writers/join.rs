use disk::Hold;
use model::Handle;
use ssh_key::rand_core::CryptoRng;

use super::{Invite, Open, Writer, Writers};
use crate::error::Error;
use crate::kept::{self, All};
use crate::keys::Account;

impl Writers {
    /// Makes an invite nobody has used, given by `from`.
    ///
    /// # Errors
    /// When it cannot be written.
    pub fn invite(&self, from: Option<&Handle>, random: &mut impl CryptoRng) -> exn::Result<Invite, Error> {
        loop {
            let Some(invite) = Invite::random(random) else { exn::bail!(Error::Keep { path: self.layout.invites() }) };
            if self.open(&invite).create(&Open { from: from.cloned() })? {
                return Ok(invite);
            }
        }
    }

    /// The invites a writer still has to give.
    ///
    /// # Errors
    /// When they cannot be read.
    pub fn unused(&self, handle: &Handle) -> exn::Result<Vec<Invite>, Error> {
        let mut unused = Vec::new();
        for invite in self.find(handle)?.unwrap_or_default().invites {
            if self.open(&invite).exists()? {
                unused.push(invite);
            }
        }
        Ok(unused)
    }

    /// Every invite that lets someone in, and whose it is.
    ///
    /// # Errors
    /// When the folder they are in cannot be read.
    pub fn invites(&self) -> exn::Result<All<(Invite, Option<Handle>)>, Error> {
        let mut invites = All::default();
        for invite in kept::names::<Invite>(&self.layout.invites())? {
            invites.take(match self.giver(&invite) {
                // Used meanwhile, or of someone who is gone.
                Err(error) if matches!(*error, Error::Uninvited { .. }) => Ok(None),
                from => from.map(|from| Some((invite, from))),
            });
        }
        Ok(invites)
    }

    /// Takes an invite back.
    ///
    /// # Errors
    /// When there is none, or it cannot be deleted.
    pub fn revoke(&self, invite: &Invite) -> exn::Result<(), Error> {
        if self.open(invite).delete()? { Ok(()) } else { Err(Error::Uninvited { invite: invite.clone() }.into()) }
    }

    /// Whose invite this is.
    ///
    /// # Errors
    /// When there is none, it was used, or whoever gave it was closed since.
    pub fn giver(&self, invite: &Invite) -> exn::Result<Option<Handle>, Error> {
        let refused = || Error::Uninvited { invite: invite.clone() };
        let Some(Open { from }) = self.open(invite).read()? else { exn::bail!(refused()) };
        if let Some(from) = &from
            && self.find(from)?.is_none_or(|writer| writer.gone.is_some())
        {
            exn::bail!(refused());
        }
        Ok(from)
    }

    /// Makes someone a writer for an invite, with `gifts` of their own to give. Either all of it is done or none, but
    /// for a server stopped in the middle, after which the host lets the key in.
    ///
    /// # Errors
    /// When the handle, the key or the invite was taken meanwhile.
    pub fn join(
        &self,
        account: &Account,
        invite: &Invite,
        gifts: usize,
        random: &mut impl CryptoRng,
    ) -> exn::Result<Writer, Error> {
        let handle = &account.handle;
        self.free(handle)?;
        let from = self.giver(invite)?;
        let mut writer = Writer { from: from.clone(), ..Writer::default() };
        // From the record to the key, as the host's `admit` holds it.
        let hold = self.reserve(handle)?;
        if !self.writer(handle).create(&writer)? {
            exn::bail!(Error::Named { handle: handle.clone() });
        }
        // Of two who come with one invite at once, one alone deletes it.
        if !self.open(invite).delete()? {
            self.unjoin(handle)?;
            exn::bail!(Error::Uninvited { invite: invite.clone() });
        }
        // The key last: with it they are in, and until then all of this can be undone.
        let settled = self.gift(&hold, handle, &mut writer, gifts, random).and_then(|()| self.keys.add(account));
        if let Err(error) = settled {
            for gift in &writer.invites {
                self.open(gift).delete()?;
            }
            self.unjoin(handle)?;
            self.open(invite).create(&Open { from })?;
            return Err(error);
        }
        Ok(writer)
    }

    /// Makes the name of one who did not get in anyone's again.
    pub(super) fn unjoin(&self, handle: &Handle) -> exn::Result<(), Error> {
        self.writer(handle).delete()?;
        self.layout.vacate(handle)
    }

    /// Gives a new writer `gifts` invites of their own.
    fn gift(
        &self,
        hold: &Hold,
        handle: &Handle,
        writer: &mut Writer,
        gifts: usize,
        random: &mut impl CryptoRng,
    ) -> exn::Result<(), Error> {
        for _ in 0..gifts {
            writer.invites.push(self.invite(Some(handle), random)?);
        }
        self.rewrite(hold, handle, |kept| kept.invites.clone_from(&writer.invites))
    }
}
