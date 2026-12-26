use std::sync::Arc;

use model::Place;
use russh::Error;
use tokio::task::block_in_place;

use super::Talk;
use super::say::End;
use crate::press::Desk;
use crate::ssh::scp::{Fetch, Intake, Scp, Supply, Target};

impl Talk {
    /// Does what an old scp asks.
    pub(super) async fn scp(&mut self, desk: &Arc<Desk>, scp: Scp) -> Result<End, Error> {
        match scp {
            Scp::Take(target) => self.take(desk, target).await,
            Scp::Give(fetch) => self.give(desk, fetch).await,
        }
    }

    /// Takes files and builds once, when all are there. What came before a client was cut off is whole, so it is built
    /// too.
    async fn take(&mut self, desk: &Arc<Desk>, target: Target) -> Result<End, Error> {
        // Its lines may be as long as a list.
        let pass = self.enter(&desk.list).await?;
        // Only what is sent to the top of an empty folder can be one folder too many.
        let bare = target.place == Place::Root && block_in_place(|| desk.inbox.bare());
        let (from, to) = Self::ends(&mut self.read, &self.say);
        let (from, to) = (pass.heard(from), pass.heard(to));
        let mut intake = Intake::new(Arc::clone(&desk.inbox), target, self.press.share().said, from, to);
        let ended = intake.run().await;
        let (kept, refused) = intake.count();
        drop(intake);
        let taken = pass.taken();
        drop(pass);
        // Told before what was built of it; one who is gone and cannot hear it still has it built.
        let told = match bare.then(|| block_in_place(|| desk.inbox.wrapping())).flatten() {
            Some(folder) => self.say.wrapped(&folder).await,
            None => Ok(()),
        };
        let built = if kept > 0 { self.publish(desk).await?.upload() } else { End::Done };
        if let Err(error) = ended {
            tracing::debug!(handle = %desk.handle, %error, "an scp was cut off");
            return if taken { self.taken(Self::WHOLE).await } else { self.cut().await };
        }
        told?;
        Ok(if refused > 0 { End::Failed } else { built })
    }

    /// Sends files back.
    async fn give(&mut self, desk: &Desk, fetch: Fetch) -> Result<End, Error> {
        // It has one of them open at a time.
        let Ok(_seat) = desk.open.try_acquire() else { return self.say.no(Self::OPEN).await };
        let (from, to) = Self::ends(&mut self.read, &self.say);
        let (inbox, whole, said) = (Arc::clone(&desk.inbox), desk.handle.clone(), self.press.share().said);
        match Supply::new(inbox, fetch, whole, said, from, to).run().await {
            Ok(true) => Ok(End::Done),
            // Each was told on the way.
            Ok(false) => Ok(End::Failed),
            Err(error) => {
                tracing::debug!(handle = %desk.handle, %error, "an scp did not hear to the end");
                self.say.no("not all of it was sent").await
            }
        }
    }
}
