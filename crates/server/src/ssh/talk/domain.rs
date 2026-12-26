mod page;

use std::sync::Arc;

use model::{Handle, Route, Why};
use russh::Error;
use show::{Line, Page, Tone};
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::door::Shut;
use crate::front::{Proof, State, Turned};
use crate::keys::Account;
use crate::press::{Desk, Tell};
use crate::ssh::ask::{Verb, Want};

impl Talk {
    /// Does what a writer wants of a domain of their own.
    pub(super) async fn domain(&mut self, desk: &Arc<Desk>, account: &Account, want: Want) -> Result<End, Error> {
        let Some(proof) = self.press.proof().cloned() else {
            let at = self.press.address(&desk.handle).map(|site| site.at(&Route::home()).to_string());
            let at = at.unwrap_or_else(|| desk.handle.to_string());
            return self.say.no(format!("no domains of your own here. your site is at {at}")).await;
        };
        match want {
            Want::Look => self.looked(desk, &proof).await,
            Want::Add(text) => self.add(desk, account, &proof, &text).await,
            Want::Remove(name) => self.remove_domain(desk, account, &proof, name.as_deref()).await,
        }
    }

    async fn add(&mut self, desk: &Arc<Desk>, account: &Account, proof: &Proof, text: &str) -> Result<End, Error> {
        let handle = &desk.handle;
        let added = match self.theirs(account, || proof.add(handle, text)) {
            Ok(added) => added,
            Err(why) => return self.say.no(why).await,
        };
        let (name, stays) = match added {
            Ok(added) => added,
            Err(Turned::Broken(error)) => return self.broke(handle, &error, "a domain could not be kept").await,
            Err(turned @ Turned::Blocked(_)) => {
                return self.say.no(format!("{turned}. write to {}", self.door.host())).await;
            }
            Err(turned) => return self.say.no(turned).await,
        };
        tracing::info!(%handle, %name, "a writer asked for a domain");
        let live = block_in_place(|| proof.served(handle)).as_ref() == Some(&name);
        if live {
            return self.stood(desk).await;
        }
        let head = Say::head("domain", format!("add this where you manage {}", name.apex()));
        let page = self.wanted(Page::default().line(head), desk, proof, &name).await;
        let page = stays.into_iter().fold(page, |page, stays| {
            let kept = format!("{} stays up until this one is found", stays.shown());
            page.line(Tone::Quiet.say(kept))
        });
        let check = self.say.typed(Verb::Domain, &[]).and(Tone::Quiet.say("  checks it"));
        self.say.page(&page.line(check)).await
    }

    /// Makes a change with the writer locked, if the key they came with is theirs still. What follows from it, a build too,
    /// asks for that lock itself.
    fn theirs<T>(&self, account: &Account, change: impl FnOnce() -> T) -> Result<T, Shut> {
        block_in_place(|| {
            let _hold = self.door.writers().entered(account)?;
            Ok(change())
        })
    }

    /// Says that what they asked of their domain did not happen, and whether asking again will help.
    async fn broke(&self, handle: &Handle, error: &exn::Exn<crate::Error>, what: &str) -> Result<End, Error> {
        tracing::error!(%handle, error = %Why::of(error), "{what}");
        if crate::Error::changing(error) {
            return self.say.no("domains are being changed here just now: try again in a moment").await;
        }
        self.say.sorry().await
    }

    /// Looks at the names now, and says how they stand.
    async fn looked(&mut self, desk: &Arc<Desk>, proof: &Proof) -> Result<End, Error> {
        let handle = &desk.handle;
        let before = block_in_place(|| proof.served(handle));
        if let Err(error) = self.press.look(handle).await {
            return self.broke(handle, &error, "a domain could not be looked at").await;
        }
        // Built before it is said to be there.
        if before != block_in_place(|| proof.served(handle)) {
            self.rebuilt(desk).await?;
        }
        self.stood(desk).await
    }

    async fn stood(&self, desk: &Arc<Desk>) -> Result<End, Error> {
        let page = self.domain_page(desk).await;
        self.show(page).await
    }

    /// Has the site built where it now is, and says only that it could not be: the screens of a domain are about that.
    async fn rebuilt(&self, desk: &Arc<Desk>) -> Result<(), Error> {
        let tell = Tell { colour: self.say.colour, whole: false };
        if !self.press.publish(desk, tell).first().await.live {
            self.say.note(Say::cross("your site could not be built. status says why")).await?;
        }
        Ok(())
    }

    async fn remove_domain(
        &mut self,
        desk: &Arc<Desk>,
        account: &Account,
        proof: &Proof,
        name: Option<&str>,
    ) -> Result<End, Error> {
        let handle = &desk.handle;
        let removed = match self.theirs(account, || proof.remove(handle, name)) {
            Ok(removed) => removed,
            Err(why) => return self.say.no(why).await,
        };
        let removed = match removed {
            Ok(removed) => removed,
            Err(error) => return self.broke(handle, &error, "a domain could not be removed").await,
        };
        let Some((tie, moved)) = removed else { return self.say.no("you have no such domain to remove").await };
        tracing::info!(%handle, name = %tie.name, "a writer gave a domain back");
        if moved {
            self.rebuilt(desk).await?;
        }
        let still = block_in_place(|| proof.served(handle)).is_some();
        let says = Line::from(self.site(handle)).and(if still { " stays your site" } else { " is your site again" });
        let page = Page::default().line(Say::done(says));
        let what = if tie.name.bare() || tie.twin { "records" } else { "record" };
        let delete = format!("now delete the {} {what}", tie.name.shown());
        // One that was taken or never made has nothing left to do.
        let page = if tie.state == State::Taken { page } else { page.line(Tone::Quiet.say(delete)) };
        self.say.page(&page).await
    }
}
