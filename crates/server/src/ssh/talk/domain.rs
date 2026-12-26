use std::sync::Arc;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use model::{Front, Why};
use russh::Error;
use show::{Columns, Line, Page, Tone};
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::door::Shut;
use crate::front::{Proof, State, Tie, Turned};
use crate::keys::Account;
use crate::press::Desk;
use crate::ssh::ask::{Change, Verb, Want};

impl Talk {
    /// Does what a writer wants of a domain of their own.
    pub(super) async fn domain(&mut self, desk: &Arc<Desk>, account: &Account, want: Want) -> Result<End, Error> {
        let Some(proof) = self.press.proof().cloned() else {
            let says = Say::head("domain", "this server gives writers no domains of their own");
            let at = Line::from("your site is at ").and(self.site(&desk.handle));
            return self.say.page(&Page::default().line(says).gap().line(at)).await;
        };
        match want {
            Want::Look => self.looked(desk, &proof).await,
            Want::Add(text) => self.add(desk, account, &proof, &text).await,
            Want::Remove => self.remove_domain(desk, account, &proof).await,
        }
    }

    async fn add(&mut self, desk: &Arc<Desk>, account: &Account, proof: &Proof, text: &str) -> Result<End, Error> {
        let handle = &desk.handle;
        let added = match self.theirs(account, || proof.add(handle, text)) {
            Ok(added) => added,
            Err(why) => return self.say.no(why).await,
        };
        let (name, left) = match added {
            Ok(added) => added,
            Err(Turned::Broken(error)) => {
                tracing::error!(%handle, error = %Why::of(&error), "a domain could not be kept");
                return self.say.sorry().await;
            }
            Err(turned) => return self.say.no(turned).await,
        };
        tracing::info!(%handle, %name, "a writer asked for a domain");
        if left.is_some() {
            self.publish(desk).await?;
        }
        let head = Say::head("domain", format!("add this where you manage {}", name.shown()));
        let page = Page::default().line(head).under(Columns(vec![Self::cname(proof, desk, &name)]));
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

    fn cname(proof: &Proof, desk: &Desk, name: &Front) -> [Line; 3] {
        let target = proof.target(&desk.handle);
        [Tone::Strong.say(name.to_string()).into(), "CNAME".into(), Tone::Strong.say(target).into()]
    }

    /// Looks at the name now, and says how it stands.
    async fn looked(&mut self, desk: &Arc<Desk>, proof: &Proof) -> Result<End, Error> {
        let handle = &desk.handle;
        let before = block_in_place(|| proof.fronts.served(handle).ok().flatten());
        self.press.look(handle).await;
        let book = match block_in_place(|| proof.fronts.book(handle)) {
            Ok(book) => book,
            Err(error) => {
                tracing::error!(%handle, error = %Why::of(&error), "a domain is not known");
                return self.say.sorry().await;
            }
        };
        let after = block_in_place(|| proof.fronts.served(handle).ok().flatten());
        // Built before it is said to be there.
        if before != after {
            self.publish(desk).await?;
        }
        self.say.page(&self.stands_at(desk, proof, book.tie.as_ref())).await
    }

    /// How a writer's domain stands, as a page: what is so, and the one thing to do next.
    fn stands_at(&self, desk: &Desk, proof: &Proof, tie: Option<&Tie>) -> Page {
        let handle = &desk.handle;
        let own = self.press.address(handle).map_or_else(|| handle.to_string(), |site| site.name());
        let page = Page::default();
        let Some(tie) = tie else {
            let add = self.say.typed(Verb::Domain, &[&Change::Add.to_string(), "blog.example.com"]);
            return page.line(Say::head("domain", format!("your site is at {own}"))).gap().line(add);
        };
        let name = tie.name.shown();
        let (target, caa) = (proof.target(handle), proof.caa());
        let found = tie.found.as_ref().map(|found| found.says(tie.name.as_str(), &target, &caa));
        let record = Columns(vec![Self::cname(proof, desk, &tie.name)]);
        let again = self.say.typed(Verb::Domain, &[]).and(Tone::Quiet.say("  checks again"));
        match tie.state {
            State::Live => {
                let page = page.line(Say::done(Line::from(self.site(handle)).and(" is your site"))).gap();
                match found {
                    Some(wrong) => page.line(Tone::Odd.say(wrong)).under(record),
                    None => page.line(self.say.typed(Verb::Domain, &[&Change::Remove.to_string()])),
                }
            }
            State::Waiting => {
                let page = page.line(Say::head("domain", format!("{name} is not there yet"))).gap();
                let page = found.into_iter().fold(page, Page::line);
                page.under(record).line(again)
            }
            State::Quiet => {
                let page = page.line(Say::head("domain", format!("{name} stopped pointing here"))).gap();
                let page = found.into_iter().fold(page, |page, says| page.line(Tone::Odd.say(says)));
                let kept = tie
                    .idle()
                    .map(|since| format!("ink keeps it for you until {}", Self::day(since, proof.rules.grace)));
                kept.into_iter()
                    .fold(page.under(record), |page, kept| page.line(Tone::Quiet.say(kept)).gap())
                    .line(again)
            }
        }
    }

    /// The day that is `long` after then, where ink counts days.
    fn day(then: Timestamp, long: std::time::Duration) -> String {
        let end = jiff::SignedDuration::try_from(long).ok().and_then(|long| then.checked_add(long).ok());
        TimeZone::UTC.to_datetime(end.unwrap_or(Timestamp::MAX)).date().strftime("%B %-d, %Y").to_string()
    }

    async fn remove_domain(&mut self, desk: &Arc<Desk>, account: &Account, proof: &Proof) -> Result<End, Error> {
        let handle = &desk.handle;
        let removed = match self.theirs(account, || proof.remove(handle)) {
            Ok(removed) => removed,
            Err(why) => return self.say.no(why).await,
        };
        let tie = match removed {
            Ok(tie) => tie,
            Err(error) => {
                tracing::error!(%handle, error = %Why::of(&error), "a domain could not be removed");
                return self.say.sorry().await;
            }
        };
        let Some(tie) = tie else { return self.say.no("you have no domain to remove").await };
        tracing::info!(%handle, name = %tie.name, "a writer gave a domain back");
        if tie.state == State::Live {
            self.publish(desk).await?;
        }
        let says = Line::from(self.site(handle)).and(" is your site again");
        let delete = format!("delete the CNAME of {}", tie.name.shown());
        self.say.page(&Page::default().line(Say::done(says)).line(Tone::Quiet.say(delete))).await
    }
}
