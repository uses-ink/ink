use std::sync::Arc;

use disk::Refusal;
use model::{Path, Why};
use russh::{ChannelMsg, Error};
use tokio::task::block_in_place;
use tokio::time::timeout;

use super::Talk;
use super::say::End;
use crate::press::Desk;

impl Talk {
    /// Takes a file from a pipe. One that ends without its end being said was cut off, and is not kept.
    pub(super) async fn pipe(&mut self, desk: &Arc<Desk>, path: &Path) -> Result<End, Error> {
        let Ok(_seat) = desk.open.try_acquire() else {
            return self.say.no(Self::OPEN).await;
        };
        let taken = async {
            let mut draft = block_in_place(|| desk.inbox.draft(path))?;
            let mut bytes = 0;
            loop {
                // The connection counts as alive while it answers, so the wait for a piece has an end of its own.
                match timeout(self.pace.idle, self.read.wait()).await.unwrap_or_default() {
                    Some(ChannelMsg::Data { data: piece }) => {
                        block_in_place(|| draft.write(bytes, &piece))?;
                        bytes += piece.len() as u64;
                    }
                    Some(ChannelMsg::Eof) => break,
                    Some(ChannelMsg::Close) | None => return Ok(None),
                    Some(_) => {}
                }
            }
            if bytes > 0 {
                block_in_place(|| draft.keep().and_then(|()| desk.inbox.settle()))?;
            }
            Ok::<_, exn::Exn<disk::Error>>(Some(bytes))
        };
        match taken.await {
            Ok(Some(0)) => self.say.no(format!("nothing came in, so {path} is as it was")).await,
            Ok(Some(_)) => Ok(self.publish(desk).await?.upload()),
            Ok(None) => self.cut().await,
            Err(error) => {
                let why = Refusal::of(&error);
                tracing::debug!(handle = %desk.handle, error = %Why::of(&error), "a file was refused");
                self.say.no(why).await
            }
        }
    }
}
