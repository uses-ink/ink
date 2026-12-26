//! The `ink` binary.

use std::process::ExitCode;

use ink_cli::Ink;

fn main() -> ExitCode {
    Ink::end(Ink::asked().run())
}
