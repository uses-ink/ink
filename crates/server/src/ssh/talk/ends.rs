use std::io::{Error, ErrorKind};
use std::pin::Pin;

use futures_util::stream::{self, StreamExt as _};
use russh::{ChannelMsg, ChannelReadHalf};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_io_timeout::TimeoutReader;
use tokio_util::io::StreamReader;

use super::Talk;
use super::say::Say;

impl Talk {
    /// Both ends of the channel as streams, given up when the client stalls: the connection counts as alive as long
    /// as it answers. What comes in ends when the client says so, and breaks off when the connection does.
    pub(super) fn ends(
        read: &mut ChannelReadHalf,
        say: &Say,
    ) -> (impl AsyncRead + Unpin + Send, Pin<Box<dyn AsyncWrite + Send>>) {
        let came = stream::unfold(read, async |read| {
            loop {
                break match read.wait().await {
                    Some(ChannelMsg::Data { data: piece }) => Some((Ok(piece), read)),
                    Some(ChannelMsg::Eof | ChannelMsg::Close) => None,
                    Some(_) => continue,
                    None => Some((Err(Error::from(ErrorKind::ConnectionReset)), read)),
                };
            }
        });
        let mut from = TimeoutReader::new(StreamReader::new(Box::pin(came.fuse())));
        from.set_timeout(Some(say.idle));
        (Box::pin(from), say.stream())
    }
}
