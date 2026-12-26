//! What a look in the DNS finds of a name.

use model::{Front, Handle};

use tokio::task::block_in_place;

use super::Proof;
use crate::error::Error;
use crate::front::{Found, Issue, Lost};

impl Proof {
    /// The most CNAMEs followed from one name.
    const HOPS: usize = 8;

    /// Looks at a writer's name, and serves it or stops as that says. Whose sites are to be built again.
    ///
    /// # Errors
    /// When what is kept cannot be read or written.
    pub async fn look(&self, handle: &Handle) -> exn::Result<Vec<Handle>, Error> {
        let Some(tie) = block_in_place(|| self.fronts.book(handle))?.tie else { return Ok(Vec::new()) };
        let blocked = block_in_place(|| self.fronts.blocked(&tie.name))?;
        let found = if blocked { Found::Blocked } else { self.find(handle, &tie.name).await };
        tracing::debug!(%handle, name = %tie.name, ?found, "looked at a domain");
        block_in_place(|| self.settle(handle, &tie.name, found))
    }

    /// What the DNS says of a name that is to be a writer's.
    async fn find(&self, handle: &Handle, name: &Front) -> Found {
        match self.followed(handle, name).await {
            Ok(Found::Theirs) => self.allowed(name).await,
            Ok(found) => found,
            Err(_) => Found::Silent,
        }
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
        Ok(if led {
            Found::Elsewhere(at)
        } else if self.dns.addressed(&at).await? {
            Found::Address
        } else {
            Found::Nothing
        })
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
