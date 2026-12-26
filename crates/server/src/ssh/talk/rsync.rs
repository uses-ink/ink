use std::sync::Arc;

use model::Why;
use russh::Error;
use show::{Line, Tone};

use super::Talk;
use super::say::End;
use crate::press::{Desk, Share};

impl Talk {
    /// What rsync ends with when not all it sent was kept.
    const PARTIAL: End = End::Code(23);

    /// Takes files over rsync and builds once, when all are there. What came before a client was cut off is whole,
    /// so it is built too.
    pub(super) async fn rsync(&mut self, desk: &Arc<Desk>, words: Vec<String>) -> Result<End, Error> {
        let pass = self.enter(&desk.list).await?;
        let bare = tokio::task::block_in_place(|| desk.inbox.bare());
        let (from, to) = Self::ends(&mut self.read, &self.say);
        let Share { said, notes, .. } = self.press.share();
        let limits = rsync::Limits { said, notes };
        let (from, to) = (pass.heard(from), pass.heard(to));
        let intake = rsync::Intake::new(Arc::clone(&desk.inbox), words, rand::random(), limits, from, to);
        let rsync::Outcome { mut tally, ended, told, dry, rooted } = intake.run().await;
        let taken = pass.taken();
        drop(pass);
        // The names are on the disk before anyone hears of them. When that is not known, the files are there all the same:
        // they are told of, with what went wrong, and built.
        if let Err(error) = tokio::task::block_in_place(|| desk.inbox.settle()) {
            tracing::error!(handle = %desk.handle, error = %Why::of(&error), "what an rsync sent is not known to be safe");
            tally.refuse(disk::Refusal::of(&error));
        }
        if let Err(error) = &ended {
            tracing::debug!(handle = %desk.handle, error = %Why::of(error), "an rsync ended early");
        }
        let meant = bare && rooted && !dry && ended.is_ok();
        let wrapped = meant.then(|| tokio::task::block_in_place(|| desk.inbox.wrapping())).flatten();
        // Whether they still hear it or not, what they sent is built.
        let heard = async {
            if !told {
                self.say.tally(&tally).await?;
                if taken {
                    self.taken(if dry { "a dry run changes nothing" } else { Self::WHOLE }).await?;
                } else if let Err(error) = &ended {
                    self.say.no(&**error).await?;
                }
            }
            if let Some(folder) = &wrapped {
                self.say.wrapped(folder).await?;
            }
            Ok::<_, Error>(())
        };
        let heard = heard.await;
        let built = if tally.changed {
            self.publish(desk).await?
        } else {
            if ended.is_ok() && !tally.short && !dry {
                let same = Line::from("nothing is new, so ").and(self.site(&desk.handle)).and(" is as it was");
                self.say.note(same).await?;
                self.say.note(self.say.typed(None, &[]).and(Tone::Quiet.say("  how it stands"))).await?;
            }
            End::Done
        };
        heard?;
        Ok(match ended {
            Err(error) => End::Code(error.code()),
            Ok(()) if tally.short || matches!(built, End::Failed | End::Off) => Self::PARTIAL,
            Ok(()) => End::Done,
        })
    }
}
