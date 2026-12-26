use model::Tells;
use std::pin::pin;
use std::sync::Arc;

use crate::ssh::STOPPING;
use russh::Error;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWriteExt as _};
use tokio::sync::watch;
use tokio::task::block_in_place;
use tokio::time::sleep;

use super::Talk;
use super::say::{End, Say};
use crate::press::{Desk, Share};
use crate::ssh::sftp::{Changes, Sftp};

impl Talk {
    /// How much of what a client asks is passed on at once.
    const PIECE: usize = 32 << 10;

    /// Lets the folder be read and changed until they are done, building it whenever it has been quiet a while
    /// and at the end.
    pub(super) async fn sftp(&mut self, desk: &Arc<Desk>) -> Result<End, Error> {
        let Share { notes, open, .. } = self.press.share();
        let bare = block_in_place(|| desk.inbox.bare());
        let (told, mut changes) = watch::channel(Changes::new(notes));
        let (near, far) = tokio::io::duplex(64 << 10);
        russh_sftp::server::run(far, Sftp::new(&self.press, desk, open, told)).await;
        let (from, mut to) = tokio::io::split(near);
        let mut answers = pin!(Self::answers(&self.say, from, changes.clone()));
        let (read, stop, quiet) = (&mut self.read, &self.stop, self.pace.quiet);
        let mut writing = changes.clone();
        let asked = async move {
            let (mut from, mut piece) = (read.make_reader(), vec![0; Self::PIECE]);
            let mut stopped = false;
            loop {
                // Once the server stops: with no file on its way, and nothing more asked for a moment. A client that
                // sends one file after the other is not quiet between them.
                let idle = async {
                    stop.cancelled().await;
                    drop(writing.wait_for(|changes| changes.writing == 0).await);
                    sleep(quiet).await;
                };
                let came = tokio::select! {
                    came = from.read(&mut piece) => came,
                    () = idle => {
                        stopped = true;
                        break;
                    }
                };
                let Ok(came @ 1..) = came else { break };
                let Some(came) = piece.get(..came) else { break };
                if to.write_all(came).await.is_err() {
                    break;
                }
            }
            let _ = to.shutdown().await;
            stopped
        };
        // One who hears no more answers asks for nothing more: both ways end, and with them the session.
        let asked = async {
            tokio::select! {
                stopped = asked => (stopped, answers.as_mut().await),
                told = answers.as_mut() => (false, told),
            }
        };
        let (say, press, settle) = (&self.say, &self.press, self.pace.settle);
        let tell = say.telling(Tells::News);
        let built = async {
            let (mut built, mut end) = (0, End::Done);
            loop {
                let count = changes.borrow_and_update().count;
                tokio::select! {
                    // Its other half goes with the sftp session. A write says so too, so a file on its way is no
                    // quiet, and one left open by an editor holds up nothing.
                    more = changes.changed() => if more.is_err() { break },
                    () = sleep(settle), if count > built => {
                        built = count;
                        // They may be gone by the time it is told, and what came meanwhile is still to be built.
                        end = say.live(&mut press.publish(desk, tell)).await.unwrap_or(End::Failed);
                    }
                }
            }
            let seen = changes.borrow().clone();
            // Told before what was built of it; one who is gone and cannot hear it still has it built.
            let wrapped = bare.then(|| block_in_place(|| desk.inbox.wrapping())).flatten();
            let told = match wrapped {
                Some(folder) => say.wrapped(&folder).await,
                None => Ok(()),
            };
            if seen.count > built {
                end = say.live(&mut press.publish(desk, tell)).await?;
            }
            told?;
            let end = if seen.sent { end.upload() } else { end };
            Ok::<_, Error>((if seen.tally.short { End::Failed } else { end }, seen.tally))
        };
        let ((stopped, told), built) = tokio::join!(asked, built);
        let (end, tally) = built?;
        self.say.tally(&tally.rest(told)).await?;
        if stopped {
            self.say.note(format!("{STOPPING}: what you saved is kept")).await?;
        }
        Ok(end)
    }

    /// Passes on the answers, each after what was refused before it, and gives how many notes that were. Clients show
    /// little of what sftp itself says, and some leave at the first thing refused.
    async fn answers(say: &Say, mut from: impl AsyncRead + Unpin, changes: watch::Receiver<Changes>) -> usize {
        let (mut out, mut piece, mut told) = (say.stream(), vec![0; Self::PIECE], 0);
        while let Ok(came @ 1..) = from.read(&mut piece).await {
            let fresh = changes.borrow().tally.notes.get(told..).unwrap_or_default().to_vec();
            told += fresh.len();
            let Some(piece) = piece.get(..came) else { break };
            let passed = async {
                for note in &fresh {
                    say.aside(&format!("{note}\n")).await.map_err(std::io::Error::other)?;
                }
                out.write_all(piece).await?;
                out.flush().await
            };
            if passed.await.is_err() {
                break;
            }
        }
        told
    }
}
