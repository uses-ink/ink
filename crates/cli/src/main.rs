//! The `ink` binary.

use std::process::ExitCode;

use clap::Parser;
use ink_cli::Ink;

fn main() -> ExitCode {
    Ink::end(Ink::parse().run())
}
