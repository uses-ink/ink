//! The `ink-server` binary.

mod command;

use std::process::ExitCode;

use command::{Server, graded};
use exn::Exn;
use model::Coded;
use show::Screen;

/// A failure of a command, drawn.
type Failure<'a> = show::Failure<'a, (ink_server::Mistake, ink_server::Error, disk::Error)>;

fn main() -> ExitCode {
    match Server::read(&std::env::args_os().collect::<Vec<_>>(), std::env::vars_os()) {
        Ok(server) => server.run().unwrap_or_else(|failure| end(&failure)),
        Err(mistake) => end(&mistake),
    }
}

/// Says why, and gives the code to end with.
fn end<E: Coded + Send + Sync>(error: &Exn<E>) -> ExitCode {
    let failure = Failure::of(error);
    // Under systemd the journal is told that this is an error, as it is for each line of the log.
    let stream = std::env::vars_os().find(|(name, _)| name == "JOURNAL_STREAM");
    let stream = stream.and_then(|(_, stream)| stream.into_string().ok());
    Screen::print(&graded(stream.as_deref(), &failure.drawn(&Screen::stderr())));
    ExitCode::from(failure.blame().exit())
}
