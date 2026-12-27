use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use disk::{Boot, Inbox, Published, Sight};
use home::Here;
use model::{Handle, Tells, Why};
use tokio::task::JoinSet;
use tokio::time::Instant;
use tracing::Instrument as _;

use super::made::{Made, Program};
use super::{Press, Tell};
use crate::error::Error;
use crate::kept::{self, All, Kept};
use crate::took::ms;

impl Press {
    /// How long after a failure ink's own pages are tried again, and a site that is not shown. It doubles each time, for
    /// ink's own up to the second.
    pub(super) const SOON: Duration = Duration::from_secs(1);
    const SELDOM: Duration = Duration::from_mins(5);

    /// Has the web show no site that may be older than what its writer was told: one from before the system was started,
    /// of a folder that is due. A power cut takes the last site away and leaves the one before it, with what was deleted
    /// since, or a writer or the host took it down. Asked before anyone can read.
    pub fn doubt(&self) {
        let boot = Boot::now();
        // What cannot be read here is told of by who goes on with it.
        let due = kept::names(&self.layout.dues()).ok().map(BTreeSet::<Handle>::from_iter);
        let names = self.layout.everyone().map(|all| all.there).unwrap_or_default();
        let mut names: BTreeSet<_> = names.into_iter().chain(due.iter().flatten().cloned()).collect();
        names.retain(|handle| {
            let gone = self.writers.closed(handle).unwrap_or(true);
            let due = due.as_ref().is_none_or(|due| due.contains(handle));
            let stood = || Inbox::stood(&self.layout.due(handle)).unwrap_or(false);
            let since = || {
                let sight = Sight::of(&self.layout.site(handle), boot.as_ref());
                sight.is_ok_and(|sight| sight.is_none_or(|sight| sight.since(boot.as_ref())))
            };
            gone || (due && !stood() && !since())
        });
        self.web.doubt(names);
    }

    /// Builds what was still to be built when the server last stopped, however it did, and every site that is not
    /// there: a backup needs only what cannot be made again. What cannot be read is logged and left alone, for sites are
    /// up already and the others of them stay so.
    pub fn resume(self: &Arc<Self>) {
        let boot = Boot::now();
        let writers = self.writers.clone();
        let mut all = self.layout.everyone().unwrap_or_else(|error| All { there: Vec::new(), bad: vec![error] });
        let mut due = kept::names(&self.layout.dues()).map_or_else(
            |error| {
                all.bad.push(error);
                // Any of them may be.
                all.there.iter().filter(|handle| self.layout.sent(handle)).cloned().collect()
            },
            BTreeSet::from_iter,
        );
        for error in &all.bad {
            tracing::error!(error = %Why::of(error), "ink goes on without this: ink-server check says what to do");
        }
        let names = all.there;
        for error in self.layout.sweep(&names).bad {
            tracing::error!(error = %Why::of(&error), "what a stop left half written is there still");
        }
        let mut there = Vec::new();
        for handle in &names {
            if !self.layout.sent(handle) {
                // Before anyone can come: the folder of one who got no further than wanting the name.
                if let Err(error) = self.layout.hold(handle).and_then(|_hold| self.layout.vacate(handle)) {
                    tracing::error!(%handle, error = %Why::of(&error), "ink goes on without this writer");
                }
                continue;
            }
            if due.contains(handle) {
                continue;
            }
            match self.stands(handle, boot.as_ref()) {
                Some(site) => there.push((handle.clone(), site.by().map(Made))),
                None => drop(due.insert(handle.clone())),
            }
        }
        let press = Arc::clone(self);
        let work = async move {
            for handle in names {
                if let Err(error) = tokio::task::block_in_place(|| writers.finish(&handle)) {
                    tracing::error!(%handle, error = %Why::of(&error), "whether they are gone, and all that goes with them, is not known");
                }
            }
            let made = tokio::select! {
                () = press.stop.cancelled() => return,
                made = press.made.wait() => *made,
            };
            let old: Vec<_> = there.into_iter().filter(|(_, by)| *by != Some(made)).map(|(handle, _)| handle).collect();
            if !old.is_empty() {
                tracing::info!(sites = old.len(), "made by another program or for another domain, and built again");
            }
            // Whose site is there waits for those whose is not, or not all of it.
            let due: Vec<_> = due.into_iter().chain(old).collect();
            // Only so many at once, which leaves a turn for those who send something now. The rest waits for the next
            // start when this server stops meanwhile.
            let (start, sites, mut under) = (Instant::now(), due.len(), JoinSet::new());
            for handle in due {
                tokio::select! { () = press.stop.cancelled() => break, () = press.beside(&mut under) => {} }
                if press.work.is_closed() {
                    break;
                }
                // Else they sent something since, and it was built with that.
                if tokio::task::block_in_place(|| press.lacks(&handle, made, boot.as_ref())) {
                    let press = Arc::clone(&press);
                    under.spawn(async move { press.relight(&handle).await }.in_current_span());
                }
            }
            while let Some(done) = under.join_next().await {
                Self::over(done);
            }
            if sites > 0 && !press.work.is_closed() {
                tracing::info!(sites, took_ms = ms(start.elapsed()), "no site is left to build");
            }
        };
        self.spawn(work.instrument(tracing::error_span!("start")));
    }

    /// Says that sites are made by `maker`, which all builds wait for.
    pub fn identify(&self, maker: &Program) {
        // A second time it is the same.
        let _ = self.made.set(Made::by(maker, &(&self.domain, self.proof().is_some(), self.worker.search > 0)));
    }

    /// Has ink's own pages made by `itself`, for a server that is `here`, and again after a while when that fails: whoever
    /// asks for one has to [wait](Web::expect) by now.
    pub fn furnish(&self, itself: Program, here: Here) {
        let (web, limit, stop) = (Arc::clone(&self.web), self.worker.time, self.stop.clone());
        let make = async move {
            let mut wait = Self::SOON;
            loop {
                let start = Instant::now();
                match web.furnish(&itself, &here, limit).await {
                    Ok(new) => {
                        if new {
                            tracing::info!(took_ms = ms(start.elapsed()), "ink's own pages are new");
                        }
                        // Until a reader finds them broken.
                        web.broken_home().await;
                        wait = Self::SOON;
                    }
                    Err(error) => {
                        let (error, again_ms) = (Why::of(&error), ms(wait));
                        tracing::error!(%error, again_ms, "ink's own pages could not be built, which is tried again");
                        tokio::time::sleep(wait).await;
                        wait = (wait * 2).min(Self::SELDOM);
                    }
                }
            }
        };
        self.spawn(async move { stop.run_until_cancelled(make).await });
    }

    /// Whether a site is still to be built, or was not made by this.
    fn lacks(&self, handle: &Handle, made: Made, boot: Option<&Boot>) -> bool {
        // A mark that cannot be asked for may be there.
        self.layout.due(handle).try_exists().unwrap_or(true)
            || self.stands(handle, boot).is_none_or(|site| site.by() != Some(made.0))
    }

    pub(super) async fn redo(self: &Arc<Self>, handle: &Handle) {
        // Opening a desk counts all that is in the folder, and one who is closed gets no site.
        let desk = tokio::task::block_in_place(|| match self.desk(handle) {
            // Who is let in again has their site made due first, and is here once their lock is free.
            Err(error) if matches!(*error, Error::Closed { .. }) => {
                self.writers.finish(handle).and_then(|()| self.desk(handle))
            }
            desk => desk,
        });
        match desk {
            Ok(desk) => {
                // Else a stop between its pages and its pictures would leave it without those.
                if let Err(error) = tokio::task::block_in_place(|| Kept::at(self.layout.due(handle)).create(&())) {
                    tracing::error!(%handle, error = %Why::of(&error), "that a site is being built is not written down");
                }
                // The pictures go on by themselves: all pages come first.
                self.publish(&desk, Tell { tells: Tells::Nobody, ..Tell::default() }).first().await;
            }
            Err(error) if matches!(*error, Error::Closed { .. }) => {}
            Err(error) => {
                tracing::error!(%handle, error = %Why::of(&error), "a folder could not be opened, or deleted with who is gone");
            }
        }
    }

    /// The site of a writer, if one is there and whole.
    fn stands(&self, handle: &Handle, boot: Option<&Boot>) -> Option<Arc<Published>> {
        let sight = Sight::of(&self.layout.site(handle), boot);
        let site = sight.and_then(|sight| sight.filter(Sight::sound).map_or(Ok(None), |sight| sight.site()));
        site.unwrap_or_else(|error| {
            tracing::error!(%handle, error = %Why::of(&error), "a site cannot be read, and is built again");
            None
        })
    }
}
