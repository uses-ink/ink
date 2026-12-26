use russh::{ChannelMsg, ChannelReadHalf};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// The side of a channel that is read, before it is known what for. What comes until then is dropped: a message no
/// one takes would hold up the whole connection, and everything that could end it.
#[derive(Debug)]
pub struct Idle {
    stop: oneshot::Sender<()>,
    reading: JoinHandle<ChannelReadHalf>,
}

impl Idle {
    /// Reads `half` until it is taken or the channel ends.
    pub fn over(mut half: ChannelReadHalf) -> Self {
        let (stop, mut stopped) = oneshot::channel();
        let reading = tokio::spawn(async move {
            loop {
                tokio::select! {
                    biased;
                    _ = &mut stopped => return half,
                    came = half.wait() => if matches!(came, None | Some(ChannelMsg::Close)) { return half }
                }
            }
        });
        Self { stop, reading }
    }

    /// Gives it back, with nothing lost of what comes from now on; `None` when reading it broke.
    pub async fn take(self) -> Option<ChannelReadHalf> {
        // It has stopped by itself when nobody hears this.
        let _ = self.stop.send(());
        self.reading.await.ok()
    }
}
