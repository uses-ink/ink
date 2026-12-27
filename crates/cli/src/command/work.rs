mod allowed;
mod press;
mod shrink;
mod unpack;
mod unsaid;

use std::sync::{Arc, Barrier};

use clap::Subcommand;
use exn::ResultExt;
use model::{Blame, Size};
use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;
use rustix::process::{Resource, Rlimit, setrlimit};
use show::Screen;
use store::{Disk, Shelf};

use crate::command::keep::Keep;
use crate::error::Error;
use press::Press;
use shrink::Shrink;
use unpack::Unpack;

/// What a server has a process apart do with what one writer sent. It runs these itself, as commands of its own program.
#[derive(Debug, Subcommand)]
pub enum Work {
    /// Build one writer's folder for a server, as often as it asks; it runs this itself.
    #[command(hide = true)]
    Press(Box<Press>),
    /// Shrink pictures of one writer's folder for a server; it runs this itself.
    #[command(hide = true)]
    Shrink(Box<Shrink>),
    /// Read what was pushed to a server; it runs this itself.
    #[command(hide = true)]
    Unpack(Unpack),
}

impl Work {
    /// Does it.
    ///
    /// # Errors
    /// What stopped it.
    pub fn run(self) -> exn::Result<(), Error> {
        Self::quiet();
        match self {
            Self::Press(command) => command.run(),
            Self::Shrink(command) => command.run(),
            Self::Unpack(command) => command.run(),
        }
    }

    /// Has a panic name its place and not its words, which may quote what was sent: whoever runs the server logs this.
    fn quiet() {
        std::panic::set_hook(Box::new(|panic| {
            let place = panic.location().map_or_else(|| "an unknown place".to_owned(), ToString::to_string);
            Screen::print(&format!("ink gave up at {place}\n"));
        }));
    }
}

/// Stops this process when it takes more than `now` memory, which others can raise to `most`; once it is confined, it
/// cannot itself. When it stops so, or for another reason, nothing it held is written to the disk.
fn memory(now: Size, most: Size) -> exn::Result<(), Error> {
    // The system keeps eight bytes for each page of 4096 that was looked at, which it does not count as memory of the
    // process: with addresses for 64 times the limit, that is an eighth of it at most.
    const ADDRESSES: u64 = 64;
    let same = |limit| Rlimit { current: Some(limit), maximum: Some(limit) };
    let limits = [
        (Resource::Data, Rlimit { current: Some(now.0), maximum: Some(most.0) }),
        (Resource::As, same(most.0.saturating_mul(ADDRESSES))),
        (Resource::Core, same(0)),
    ];
    let set = limits.into_iter().try_for_each(|(what, limit)| setrlimit(what, limit));
    set.map_err(std::io::Error::from).or_raise(|| Error::Memory { most })
}

/// Ends this process with stdin, wherever it is, for whoever asked is gone then: a site is put in place in one step, and so
/// is each thing in the cache. The thread that does it is at work when this returns.
fn tether() {
    let up = Arc::new(Barrier::new(2));
    let there = Arc::clone(&up);
    std::thread::spawn(move || {
        there.wait();
        let stdin = std::io::stdin();
        // Asked for nothing, it wakes only when the other end is closed.
        let mut end = [PollFd::new(&stdin, PollFlags::empty())];
        while let Ok(0) | Err(Errno::INTR) = poll(&mut end, None) {}
        std::process::exit(Blame::Machine.exit().into());
    });
    up.wait();
}

impl Keep {
    /// The same, when anything was put there after `made` things were: a sweep looks at all there is. Gives back what
    /// went wrong.
    fn swept(&self, kept: &Shelf<Disk>, made: u64) -> Option<exn::Exn<Error>> {
        let swept = (kept.made() > made).then(|| self.sweep(kept)).flatten();
        Self::told(kept, swept).map(|(trouble, _)| trouble)
    }
}
