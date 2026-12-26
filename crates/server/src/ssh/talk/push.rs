use std::sync::Arc;

use model::Why;
use russh::Error;

use super::Talk;
use super::say::End;
use crate::press::{Desk, Tell};

impl Talk {
    /// Takes a push. The site is built before git hears how it went, so one that does not build is a push refused,
    /// and can be pushed again.
    pub(super) async fn push(&mut self, desk: &Arc<Desk>) -> Result<End, Error> {
        let press = Arc::clone(&self.press);
        let pass = self.enter(&desk.repo).await?;
        let (from, to) = Self::ends(&mut self.read, &self.say);
        let mut pushing = match press.push(desk, pass, from, to) {
            Ok(pushing) => pushing,
            Err(error) => {
                tracing::error!(handle = %desk.handle, error = %Why::of(&error), "a repository could not be opened");
                return self.say.sorry().await;
            }
        };
        let live = match pushing.take(&press, desk).await {
            Ok(None) => true,
            Ok(Some(tally)) => {
                let heard = self.say.tally(&tally).await;
                let told = press.publish(desk, Tell { colour: self.say.colour, whole: false }).first().await;
                // Whether they still hear it or not, their repository says what is live.
                if heard.and(self.say.aside(&told.draw(&self.say.screen())).await).is_err() {
                    tracing::debug!(handle = %desk.handle, "git left before it was told");
                }
                told.live
            }
            Err(error) => {
                // What a client does or asks for is no trouble of the host's: git itself refuses `--atomic` and sha256.
                match *error {
                    git::Error::Gone | git::Error::Strange(_) | git::Error::Long => {
                        tracing::info!(handle = %desk.handle, error = %Why::of(&error), "a push ended early");
                    }
                    _ => tracing::warn!(handle = %desk.handle, error = %Why::of(&error), "a push ended early"),
                }
                let taken = pushing.taken();
                drop(pushing);
                return if taken {
                    self.taken("nothing of this push is live").await
                } else {
                    self.say.no(&*error).await
                };
            }
        };
        let short = pushing.short();
        let ended = pushing.end(live).await;
        if short {
            press.make_room(desk).await;
        }
        match ended {
            Ok(true) => Ok(End::Done),
            Ok(false) => Ok(End::Failed),
            Err(error) => {
                tracing::warn!(handle = %desk.handle, error = %Why::of(&error), "a push was not answered");
                Ok(End::Failed)
            }
        }
    }
}
