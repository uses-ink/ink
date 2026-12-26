//! Who of a writer's uploads is at work, when two cannot be at once.

use russh::Error;
use show::Tone;

use super::Talk;
use super::say::End;
use crate::press::{Lane, Pass};
use crate::took::Took;

impl Talk {
    /// What is kept of files that come one by one.
    pub(super) const WHOLE: &str = "files that came whole are kept";

    /// The turn in a `lane` of the writer's, once it is had. Who has to wait is told so at once.
    pub(super) async fn enter<'a>(&self, lane: &'a Lane) -> Result<Pass<'a>, Error> {
        if let Some(pass) = lane.try_enter() {
            return Ok(pass);
        }
        let silence = self.press.share().silence;
        let waits = format!("waiting for your earlier upload to end; after {} of silence it is cut off", Took(silence));
        self.say.note(Tone::Quiet.say(waits)).await?;
        Ok(lane.enter(silence).await)
    }

    /// Says that a newer upload took over from this one, and what of this one is `kept`.
    pub(super) async fn taken(&self, kept: &str) -> Result<End, Error> {
        self.say.no(format!("this upload went silent, so a newer one took over: {kept}")).await
    }
}
