use clap::Subcommand;
use show::Screen;

use super::press::Press;
use super::shrink::Shrink;
use super::unpack::Unpack;
use crate::error::Error;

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
