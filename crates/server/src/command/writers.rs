use std::fs::File;
use std::io::BufWriter;
use std::os::fd::AsFd as _;

use clap::{Args, Subcommand};
use exn::ResultExt;
use ink_server::{Error, Gone, Mistake, Return, Seen, Writers};
use jiff::tz::TimeZone;
use model::{Handle, Size};
use show::Columns;

use super::{Command, Root};

#[derive(Debug, Subcommand)]
pub enum Change {
    /// Shuts a writer out and takes their site down. What they sent and their keys stay, and nobody else gets the name.
    Close(Named),
    /// Undoes `close`. One who has left gets their name back, and a key with `keys add`.
    Reopen(Named),
    /// Deletes a closed writer for good: what they sent, their invites and their keys. Nobody else gets the name.
    /// If it stops halfway, run it again.
    Delete(Named),
    /// Writes all of one writer to stdout as a tar: what they sent and pushed, what ink knows of them, and their keys.
    /// Closed or without a key too.
    ///
    /// Their uploads wait while it is set aside: some 6 seconds for 100,000 files.
    Export(Named),
    /// Gives one writer more room or less than everyone has: the most their folder may hold. With no size, the same as
    /// everyone again. What a folder holds already stays on its site.
    Room {
        /// Their handle.
        handle: Handle,
        /// Like 1GiB.
        size: Option<Size>,
    },
}

/// One writer.
#[derive(Debug, Args)]
pub struct Named {
    /// Their handle.
    handle: Handle,
}

impl Change {
    /// Refuses a tar to a `terminal`.
    pub fn fits(&self, terminal: bool) -> exn::Result<(), Mistake> {
        match self {
            Self::Export(Named { handle }) if terminal => Err(Mistake::Terminal { handle: handle.clone() }.into()),
            _ => Ok(()),
        }
    }

    /// Makes the change, or with none lists every writer: who let them in, their invites or why they are gone, what
    /// they sent, and the day (UTC) of their last build.
    pub fn run(change: Option<Self>, root: &Root) -> exn::Result<(), Error> {
        let Some(change) = change else {
            let seen = Writers::new(root.there()?).seen()?;
            return Command::all(&Columns::plain(seen.there.iter().map(Self::row)), seen.bad, "no writers yet");
        };
        match change {
            Self::Close(Named { handle }) => match Writers::new(root.there()?).close(&handle)? {
                Gone::Closed => Command::say(format_args!("{handle} is closed, and their site is down\n")),
                Gone::Left => Command::say(format_args!("{handle} has left already, and nothing of theirs is here\n")),
            },
            Self::Reopen(Named { handle }) => {
                #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
                let now = jiff::Timestamp::now();
                match Writers::new(root.there()?).reopen(&handle, now)? {
                    Return::Here => Command::say(format_args!("{handle} is not closed\n")),
                    Return::Back => Command::say(format_args!(
                        "{handle} is back; a running server has their site up within a minute\n"
                    )),
                    Return::Keyless => Command::say(format_args!(
                        "{handle} may come back: ink-server keys add {handle} {handle}.pub\n"
                    )),
                }
            }
            Self::Room { handle, size } => {
                Writers::new(root.there()?).allow(&handle, size)?;
                let may = size.map_or_else(|| "what everyone may".to_owned(), |size| size.to_string());
                Command::say(format_args!(
                    "{handle} may hold {may}; a running server goes by it from their next visit\n"
                ))
            }
            Self::Export(Named { handle }) => Self::export(&handle, root),
            Self::Delete(Named { handle }) => {
                let all = Writers::new(root.there()?).delete(&handle)?;
                let said = if all {
                    format!("all of {handle} is deleted")
                } else {
                    format!("{handle} is deleted; what was still being written goes within a day, while a server runs")
                };
                Command::say(format_args!("{said}; backups hold it until they age out\n"))
            }
        }
    }

    fn export(handle: &Handle, root: &Root) -> exn::Result<(), Error> {
        let out = std::io::stdout();
        // The folder is let go of before the writing, which may take as long as whoever reads it likes.
        let mut export = Writers::new(root.there()?).export(handle)?;
        // Past the lines that stdout holds on to.
        let out = out.as_fd().try_clone_to_owned().or_raise(|| Error::Reply)?;
        export.write(BufWriter::new(File::from(out)))?;
        export.end()
    }

    fn row((handle, seen): &(Handle, Seen)) -> [String; 5] {
        let state = seen.writer.gone.map_or_else(|| format!("{} to give", seen.gifts), |gone| gone.to_string());
        let may = seen.writer.room.map_or_else(String::new, |room| format!(" of {room}"));
        let held = seen.held.map(|held| format!("{} files and folders, {}{may}", held.files, Size(held.bytes)));
        let built = seen.built.map(|built| format!("built {}", TimeZone::UTC.to_datetime(built).date()));
        let from = Command::giver(seen.writer.from.as_ref());
        [handle.to_string(), from, state, held.unwrap_or_else(|| "nothing sent".to_owned()), built.unwrap_or_default()]
    }
}
