//! The terminal of a visit: what it is sent, how it then looks, and whether all of it was meant for it.

use std::num::NonZeroU16;
use std::time::Duration;

use russh::client::Msg;
use russh::{Channel, ChannelMsg};

/// What clears a screen, and what ends a frame.
const CLEARS: &[u8] = b"\x1b[2J";
const ENDS: &[u8] = b"\x1b[?2026l";
/// What goes over to the second screen of a terminal.
const ALTERNATE: &[u8] = b"\x1b[?1049h";

pub struct Screen {
    seen: vt100::Parser,
    /// All that was sent.
    all: Vec<u8>,
    /// The size asked for last, as far as a visit uses it.
    next: (u16, u16),
}

impl Screen {
    pub fn new(columns: u32, rows: u32) -> Self {
        let size = Self::fit(columns, rows);
        Self { seen: Self::sized(size), all: Vec::new(), next: size }
    }

    /// A visit uses no more than this of any screen.
    fn fit(columns: u32, rows: u32) -> (u16, u16) {
        let within = |count: u32, most: u16| u16::try_from(count).map_or(most, |count| count.min(most));
        (within(columns, 240), within(rows, 100))
    }

    /// `vt100` panics on a screen of less than this each way, so a model is never smaller, and one that is this small
    /// is not looked at for long rows.
    const LEAST: u16 = 2;

    /// A model of a screen of this size.
    fn sized((columns, rows): (u16, u16)) -> vt100::Parser {
        let [rows, columns] =
            [rows, columns].map(|count| NonZeroU16::new(count.max(Self::LEAST)).unwrap_or(NonZeroU16::MIN));
        vt100::Parser::new(rows, columns, 0)
    }

    /// A height that is not this one, to a visit too.
    pub fn other(rows: u32) -> u32 {
        if rows >= 100 { 99 } else { rows + 1 }
    }

    /// Whether a visit sees this as the size it has already, which it answers with nothing.
    pub fn has(&self, columns: u32, rows: u32) -> bool {
        Self::fit(columns, rows) == self.next
    }

    pub fn resize(&mut self, columns: u32, rows: u32) {
        self.next = Self::fit(columns, rows);
    }

    /// Takes what comes until a whole screen was painted anew; `false` once the channel is over.
    pub async fn answer(&mut self, channel: &mut Channel<Msg>, patience: Duration) -> bool {
        let mut came = Vec::new();
        let painted = |came: &[u8]| {
            let at = came.windows(CLEARS.len()).position(|part| part == CLEARS)?;
            came[at..].windows(ENDS.len()).any(|part| part == ENDS).then_some(at)
        };
        loop {
            let message = tokio::time::timeout(patience, channel.wait()).await;
            let message =
                message.unwrap_or_else(|_| panic!("no answer at {:?} after\n{}", self.next, came.escape_ascii()));
            match message {
                Some(ChannelMsg::Data { data: bytes } | ChannelMsg::ExtendedData { data: bytes, .. }) => {
                    came.extend_from_slice(&bytes);
                    if let Some(at) = painted(&came) {
                        self.take(&came[..at]);
                        // A new one: all of it is painted anew, and one that is resized keeps marks of the rows it had.
                        let alternate = self.seen.screen().alternate_screen();
                        self.seen = Self::sized(self.next);
                        if alternate {
                            self.seen.process(ALTERNATE);
                        }
                        self.take(&came[at..]);
                        return true;
                    }
                }
                Some(ChannelMsg::Close) | None => {
                    self.take(&came);
                    return false;
                }
                Some(_) => {}
            }
        }
    }

    fn take(&mut self, bytes: &[u8]) {
        self.all.extend_from_slice(bytes);
        self.seen.process(bytes);
        let screen = self.seen.screen();
        let (rows, columns) = screen.size();
        let (rows, columns) = (rows.get(), columns.get());
        if screen.alternate_screen() && columns > Self::LEAST && self.next.0 > Self::LEAST && self.next.1 > 1 {
            let wrapped = (0..rows).find(|&row| screen.row_wrapped(row));
            assert!(wrapped.is_none(), "row {wrapped:?} is wider than {columns}:\n{}", screen.contents());
        }
    }

    /// Fails where a terminal was sent something that no page of ink means.
    pub fn check(&self) {
        let all = std::str::from_utf8(&self.all).unwrap();
        let mut left = all;
        while let Some(at) = left.find(model::steers) {
            let from = &left[at..];
            let taken = match from.as_bytes().first() {
                Some(b'\n' | b'\r') => 1,
                Some(0x1b) => sequence(from).unwrap_or_else(|| panic!("sent {:?}", from.get(..40).unwrap_or(from))),
                _ => panic!("sent {:?}", from.chars().take(20).collect::<String>()),
            };
            left = &from[taken..];
        }
    }
}

/// How long the sequence is that begins here, if it is one that ink sends.
fn sequence(from: &str) -> Option<usize> {
    let bytes = from.as_bytes();
    match bytes.get(1)? {
        // Modes, places, one way to clear, and looks.
        b'[' => {
            let end = 2 + bytes.get(2..)?.iter().position(|byte| (0x40..0x7f).contains(byte))?;
            let inner = &from[2..end];
            let numbers = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit() || byte == b';' || byte == b':');
            let meant = match bytes[end] {
                b'h' | b'l' => inner.strip_prefix('?').is_some_and(numbers),
                b'H' => numbers(inner),
                b'm' => numbers(inner) && !inner.contains("31337"),
                b'J' => inner == "2",
                _ => false,
            };
            meant.then_some(end + 1)
        }
        // A link, and what is put on the clipboard.
        b']' => {
            let body = &from[2..];
            let end = body.find(model::steers)?;
            let close = match body.as_bytes()[end..] {
                [0x07, ..] => 1,
                [0x1b, b'\\', ..] => 2,
                _ => return None,
            };
            let body = &body[..end];
            (body.starts_with("8;") || body.starts_with("52;c;")).then_some(2 + end + close)
        }
        b'\\' => Some(2),
        _ => None,
    }
}
