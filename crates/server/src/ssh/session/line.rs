use russh::server::Msg;
use russh::{Channel, ChannelWriteHalf};
use tokio::sync::OwnedSemaphorePermit;

use super::idle::Idle;
use crate::ssh::Ssh;
use crate::ssh::talk::Talk;

/// A terminal that shows a channel.
#[derive(Debug, Clone, Copy)]
pub struct Terminal {
    pub width: u16,
    pub height: u16,
    /// Whether it has few letters beyond those of a keyboard.
    pub few: bool,
}

/// A channel that is open.
pub struct Line {
    /// What comes in on it.
    pub read: Idle,
    /// What goes out.
    pub write: ChannelWriteHalf<Msg>,
    /// The terminal that shows it, if one does.
    pub terminal: Option<Terminal>,
    /// Whether whoever reads it takes colour.
    pub colour: bool,
    /// Its place among those of the connection.
    pub place: OwnedSemaphorePermit,
}

impl Line {
    /// The channel, for what was just asked on it; `None` when it is gone meanwhile.
    pub async fn talk(self, ssh: &Ssh) -> Option<Talk> {
        let ends = (self.read.take().await?, self.write);
        Some(Talk::new(ends, (self.terminal, self.colour), self.place, ssh))
    }

    pub fn new(channel: Channel<Msg>, place: OwnedSemaphorePermit) -> Self {
        let (read, write) = channel.split();
        Self { read: Idle::over(read), write, terminal: None, colour: true, place }
    }

    /// A terminal of this kind, with so many columns and rows, shows it.
    pub fn show(&mut self, kind: &str, (columns, rows): (u32, u32)) {
        // One without a window says it has none.
        let letters = |count| u16::try_from(count).ok().filter(|count| *count > 0);
        // The console of Linux has a font of 512 letters at most.
        let few = matches!(kind, "dumb" | "linux");
        self.terminal =
            Some(Terminal { width: letters(columns).unwrap_or(80), height: letters(rows).unwrap_or(24), few });
        self.colour &= kind != "dumb";
    }

    /// Takes the one thing of a client's surroundings ink goes by, and says whether this is it; see <https://no-color.org>.
    pub fn set(&mut self, name: &str, value: &str) -> bool {
        let known = name == "NO_COLOR";
        self.colour &= !known || value.is_empty();
        known
    }
}
