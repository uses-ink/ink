//! The `ink-server` binary.

mod command;

use std::process::ExitCode;

use command::Server;
use exn::Exn;
use model::Coded;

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
    failure.print();
    ExitCode::from(failure.blame().exit())
}
