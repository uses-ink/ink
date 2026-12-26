use std::fmt::Arguments;
use std::io::Write as _;

use exn::ResultExt;

use crate::error::Error;

/// Writes a line of the reply to stdout, in colour where that is a terminal.
///
/// # Errors
/// When stdout does not take it, so that no one is left with half a reply and a success.
pub fn say(line: Arguments<'_>) -> exn::Result<(), Error> {
    let mut out = anstream::stdout().lock();
    writeln!(out, "{line}").and_then(|()| out.flush()).or_raise(|| Error::Reply)
}
