//! What a look in the DNS finds of a name.

use std::collections::BTreeSet;
use std::time::Duration;

use model::{Front, Handle};

use tokio::task::block_in_place;

use super::Proof;
use crate::error::Error;
use crate::front::{Found, Issue, Lost, Record, State, Tie};

impl Proof {
    /// The most CNAMEs followed from one name.
    const HOPS: usize = 8;

    /// Looks at a writer's names, and serves them or stops as that says. Whose sites are to be built again. One asked
    /// for less than `young` ago is left alone.
    ///
    /// # Errors
    /// When what is kept cannot be read or written.
    pub async fn look(&self, handle: &Handle, young: Duration) -> exn::Result<Vec<Handle>, Error> {
        let book = block_in_place(|| self.fronts.book(handle))?;
        let mut changed = Vec::new();
        // The one wished for first: once proven it is the one they have.
        for tie in book.next.iter().chain(&book.tie) {
            let fresh = self.now().duration_since(tie.since).unsigned_abs() < young;
            if tie.state == State::Taken || (tie.state == State::Waiting && fresh) {
                continue;
            }
            changed.extend(self.tried(handle, tie).await?);
        }
        let change = self.fronts.turn().await?;
        block_in_place(|| self.expire(&change, handle))?;
        Ok(changed)
    }

    /// Looks at one name and its twin, and keeps what that says.
    pub(super) async fn tried(&self, handle: &Handle, tie: &Tie) -> exn::Result<Vec<Handle>, Error> {
        let holders = self.holders(&tie.name)?;
        let (found, twin) = if tie.state == State::Live {
            // Both at once: a twin whose DNS says nothing must not hold up the name itself.
            let (found, twin) = tokio::join!(self.find(handle, &tie.name), self.twin(handle, &tie.name));
            (found?, twin?)
        } else {
            let found = self.find(handle, &tie.name).await?;
            let twin = if found == Found::Theirs { self.twin(handle, &tie.name).await? } else { None };
            (found, twin)
        };
        tracing::debug!(%handle, name = %tie.name, ?found, ?twin, "looked at a domain");
        let change = self.fronts.turn().await?;
        // The records may have moved on while they were read, and another look have settled that.
        block_in_place(|| {
            let book = self.fronts.book(handle)?;
            if holders != self.holders(&tie.name)? || !book.next.iter().chain(&book.tie).any(|now| now == tie) {
                return Ok(Vec::new());
            }
            self.settle(&change, handle, &tie.name, found, twin)
        })
    }

    /// Whose a name and its twin are.
    fn holders(&self, name: &Front) -> exn::Result<[Option<Handle>; 2], Error> {
        let twin = name.twin().map(|twin| self.fronts.holder(&twin)).transpose()?.flatten();
        Ok([self.fronts.holder(name)?, twin])
    }

    /// What a look finds of the other name of a pair. One that may not be served is looked at all the same: the look is
    /// what drops it.
    async fn twin(&self, handle: &Handle, name: &Front) -> exn::Result<Option<Found>, Error> {
        match name.twin() {
            Some(twin) => Ok(Some(self.find(handle, &twin).await?)),
            None => Ok(None),
        }
    }

    /// What the DNS says of a name that is to be a writer's.
    async fn find(&self, handle: &Handle, name: &Front) -> exn::Result<Found, Error> {
        if block_in_place(|| self.fronts.blocked(name))? {
            return Ok(Found::Blocked);
        }
        if name.bare() && !self.rules.bare {
            return Ok(Found::Off);
        }
        let holder = block_in_place(|| self.fronts.holder(name))?;
        let asked = async {
            let found = if name.bare() {
                self.named(handle, name, holder.as_ref()).await
            } else {
                self.followed(handle, name).await
            };
            match found {
                Ok(Found::Theirs) => self.allowed(name).await,
                Ok(found) => found,
                Err(Lost) => Found::Silent,
            }
        };
        // One that takes too long told nothing.
        Ok(tokio::time::timeout(self.rules.wait, asked).await.unwrap_or(Found::Silent))
    }

    /// Follows the CNAMEs from a name. The first one that is a name under ink's domain decides.
    async fn followed(&self, handle: &Handle, name: &Front) -> Result<Found, Lost> {
        let (mut at, mut led) = (name.to_string(), false);
        for _ in 0..Self::HOPS {
            let Some(next) = self.dns.cname(&at).await? else { break };
            if let Some(whose) = self.ink.handle(&next) {
                return Ok(if whose == *handle { Found::Theirs } else { Found::Another(whose) });
            }
            (at, led) = (next, true);
        }
        if led {
            return Ok(Found::Elsewhere(at));
        }
        if !self.dns.addresses(&at).await?.is_empty() {
            return Ok(Found::Address);
        }
        let doubled = format!("{name}.{}", name.apex());
        Ok(if self.dns.cname(&doubled).await?.is_some() { Found::Doubled(doubled) } else { Found::Nothing })
    }

    /// Whether a bare name is a writer's: its TXT record names them, and every address it has is one of this server's.
    /// Neither alone will do. Whoever has it now keeps it while a record still names them.
    async fn named(&self, handle: &Handle, name: &Front, holder: Option<&Handle>) -> Result<Found, Lost> {
        let mark = format!("{}.{name}", Record::MARK);
        let said = self.dns.text(&mark).await?;
        let sites: BTreeSet<Handle> = said
            .iter()
            .filter_map(|said| self.ink.handle(&said.trim().trim_end_matches('.').to_ascii_lowercase()))
            .collect();
        let addresses = self.dns.addresses(name.as_str()).await?;
        if sites.is_empty() {
            let doubled = format!("{mark}.{name}");
            return Ok(if !self.dns.text(&doubled).await?.is_empty() {
                Found::Doubled(doubled)
            } else if addresses.is_empty() {
                Found::Nothing
            } else {
                Found::Unnamed
            });
        }
        match holder.filter(|holder| sites.contains(holder)) {
            Some(holder) if holder != handle => return Ok(Found::Another(holder.clone())),
            Some(_) => {}
            None => {
                if let Some(other) = sites.iter().find(|site| *site != handle) {
                    let several = sites.contains(handle);
                    return Ok(if several { Found::Several } else { Found::Another(other.clone()) });
                }
            }
        }
        if addresses.is_empty() {
            return Ok(Found::Unpointed);
        }
        let ours = self.dns.addresses(&self.target(handle)).await?;
        // With none of our own known, nothing can be said of theirs.
        if ours.is_empty() {
            return Err(Lost);
        }
        let strays: Vec<_> = addresses.into_iter().filter(|address| !ours.contains(address)).collect();
        Ok(if strays.is_empty() { Found::Theirs } else { Found::Strays(strays) })
    }

    /// Whether the CAA records over a name, the nearest that are there, let the certificate authority in.
    async fn allowed(&self, name: &Front) -> Found {
        for at in name.up() {
            match self.dns.caa(at).await {
                Err(_) => return Found::Silent,
                Ok(None) => {}
                Ok(Some(issues)) => {
                    let lets = issues.is_empty() || issues.iter().any(|issue| self.lets(issue));
                    return if lets { Found::Theirs } else { Found::Forbidden(at.to_owned()) };
                }
            }
        }
        Found::Theirs
    }

    fn lets(&self, issue: &Issue) -> bool {
        let ours = issue.issuer.as_deref() == Some(self.rules.issuer.as_str());
        ours && issue.account.as_ref().zip(self.rules.account.as_ref()).is_none_or(|(one, other)| one == other)
    }
}
