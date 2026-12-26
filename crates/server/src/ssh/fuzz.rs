//! Ways into what reads a client's bytes, for the targets in `fuzz/`: nothing else can reach it.

use std::sync::Arc;

use disk::Inbox;
use model::Handle;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::watch;

use super::ask::Ask;
use super::scp::{Fetch, Intake, Scp, Target};
use super::sftp::{Changes, Sftp};
use super::typing::{Typed, Typing};
use crate::error::Error;
use crate::press::Press;
pub use crate::press::fuzz::answer;

/// What the command of an ssh session came to.
#[derive(Debug, Default)]
pub struct Command {
    /// The files and folders it names.
    pub names: Vec<String>,
    /// What is said when it is not done.
    pub refusal: Option<String>,
    /// The words for rsync, when it is one.
    pub rsync: Option<Vec<String>>,
}

/// Reads the command of `ssh uses.ink <command>`.
#[must_use]
pub fn command(line: &[u8]) -> Command {
    let mut command = Command::default();
    match Ask::read(line) {
        Ask::Read(path) | Ask::Remove(path) | Ask::Pipe(path) => command.names.push(path.to_string()),
        Ask::Move { from, to, .. } => command.names.extend([from.to_string(), format!("{to:?}")]),
        Ask::List { place, .. } | Ask::Scp(Scp::Take(Target { place, .. })) => {
            command.names.push(format!("{place:?}"));
        }
        Ask::Scp(Scp::Give(Fetch { places, .. })) => {
            command.names.extend(places.iter().map(|place| format!("{place:?}")));
        }
        Ask::Rsync(words) => command.rsync = Some(words),
        Ask::No(why) => command.refusal = Some(why.to_string()),
        Ask::Visit
        | Ask::Status
        | Ask::Stats(_)
        | Ask::Settings
        | Ask::Help(_)
        | Ask::Undo(_)
        | Ask::History
        | Ask::Invites
        | Ask::Sftp
        | Ask::Push
        | Ask::Key(_)
        | Ask::Domain(_)
        | Ask::Leave(_)
        | Ask::Find(_) => {}
    }
    command
}

/// The lines someone typed, given these bytes by their terminal.
#[must_use]
pub fn typed(bytes: &[u8]) -> Vec<String> {
    let mut typing = Typing::default();
    let typed = bytes.iter().map(|&byte| typing.press(byte));
    typed.filter_map(|typed| if let Typed::Line(line) = typed { Some(line) } else { None }).collect()
}

/// Takes what an old scp says after being run with `words`, if ink takes files by those.
pub async fn scp(
    inbox: Arc<Inbox>,
    words: &[String],
    from: impl AsyncRead + Unpin,
    to: impl AsyncWrite + Unpin,
) -> bool {
    let Ok(Scp::Take(target)) = Scp::read(words) else { return false };
    // How it ends is for the client; what it did to the folder is what is checked.
    let _ = Intake::new(inbox, target, 4096, from, to).run().await;
    true
}

/// An sftp session of `handle` over `stream`, to its end; says what would be told of it then.
///
/// # Errors
/// When the writer's desk cannot be set up.
pub async fn sftp(
    press: &Arc<Press>,
    handle: &Handle,
    stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
) -> exn::Result<String, Error> {
    let desk = press.desk(handle)?;
    let share = press.share();
    let (told, mut changes) = watch::channel(Changes::new(share.notes));
    russh_sftp::server::run(stream, Sftp::new(press, &desk, share.open, told)).await;
    while changes.changed().await.is_ok() {}
    Ok(changes.borrow().tally.to_string())
}
