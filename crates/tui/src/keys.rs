mod paste;

use std::time::Duration;

use paste::{Paste, Took};
use termina::Parser;
use termina::event::{Event, KeyCode, KeyEvent, KeyEventKind, Modifiers, MouseButton, MouseEvent, MouseEventKind};

/// What someone pressed, as far as anything is done about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// An arrow.
    Up,
    /// An arrow.
    Down,
    /// An arrow.
    Left,
    /// An arrow.
    Right,
    /// Tab.
    Next,
    /// Shift and tab.
    Before,
    /// Return.
    Enter,
    /// To get out.
    Escape,
    /// To erase what is before.
    Backspace,
    /// To erase what is after.
    Delete,
    /// To the start.
    Home,
    /// To the end.
    End,
    /// A screen up.
    PageUp,
    /// A screen down.
    PageDown,
    /// A letter.
    Char(char),
    /// A letter of what was pasted.
    Pasted(char),
    /// Ctrl-U: all that was typed goes.
    Clear,
    /// Ctrl-W: its last word goes.
    Word,
    /// Ctrl-C or Ctrl-D.
    Stop,
    /// Ctrl-L: all of the screen is sent again.
    Redraw,
    /// The mouse, on this letter.
    Click(u16, u16),
    /// The wheel up, over this letter.
    WheelUp(u16, u16),
    /// The wheel down.
    WheelDown(u16, u16),
}

/// Reads keys out of what a terminal sends.
#[derive(Debug, Default)]
pub struct Keys {
    parser: Parser,
    paste: Paste,
    /// The most bytes it may hold of something that has not ended.
    held: usize,
    /// Whether the last byte was an escape that nothing has come of yet.
    escape: bool,
}

impl Keys {
    /// No key is longer.
    const LONGEST: usize = 256;
    /// What ctrl-c sends, and what escape does.
    const STOP: u8 = 0x03;
    const ESCAPE: u8 = 0x1b;
    /// How long an escape at the end of what came is to be kept for the rest of a key that a slow line has cut.
    pub const WAIT: Duration = Duration::from_millis(50);

    /// The keys in these bytes. An escape at their end may be the start of a key: it waits for [`Self::passed`].
    pub fn read(&mut self, bytes: &[u8]) -> Vec<Key> {
        // A paste whose closing mark was lost takes every key after it. This one, sent by itself, ends it.
        if bytes == [Self::STOP] && self.paste.abandon() {
            self.forget();
            return vec![Key::Stop];
        }
        let mut keys = Vec::new();
        // What comes next goes on with a kept escape only if it opens a sequence: a letter was pressed after it.
        if !matches!(bytes.first(), None | Some(b'[' | b'O')) {
            keys.extend(self.passed());
        }
        for (nth, &byte) in bytes.iter().enumerate() {
            match self.paste.take(byte) {
                Took::Pressed => {
                    let escape = byte == Self::ESCAPE;
                    // A second escape: the first was the key of that name, and what follows the second begins anew.
                    if escape && nth > 0 {
                        keys.extend(self.passed());
                    }
                    self.parser.parse(&[byte], escape || nth + 1 < bytes.len());
                    self.held += 1;
                    let mut came = false;
                    while let Some(event) = self.parser.pop() {
                        (self.held, came) = (0, true);
                        keys.extend(Key::of(&event));
                    }
                    self.escape = escape && !came;
                    if self.held > Self::LONGEST {
                        self.forget();
                    }
                }
                // What it held of the mark is no key.
                Took::Began => self.forget(),
                Took::Kept => {}
                Took::Pasted(letters) => keys.extend(letters),
            }
        }
        keys
    }

    /// Whether an escape is kept, which [`Self::passed`] is to be asked for once [`Self::WAIT`] is over.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.escape
    }

    /// Time has passed with nothing more: an escape that was kept is the key of that name. It reads no clock itself.
    pub fn passed(&mut self) -> Vec<Key> {
        if !std::mem::take(&mut self.escape) {
            return Vec::new();
        }
        self.parser.parse(&[], false);
        let mut keys = Vec::new();
        // Only what came to something is no longer held: the rest counts towards [`Self::LONGEST`] still.
        while let Some(event) = self.parser.pop() {
            self.held = 0;
            keys.extend(Key::of(&event));
        }
        keys
    }

    /// Drops what has not ended.
    fn forget(&mut self) {
        (self.parser, self.held, self.escape) = (Parser::default(), 0, false);
    }
}

impl Key {
    fn of(event: &Event) -> Option<Self> {
        let KeyEvent { code, kind, modifiers, .. } = match event {
            Event::Key(key) => key,
            Event::Mouse(MouseEvent { kind, column, row, .. }) => {
                return match kind {
                    MouseEventKind::Down(MouseButton::Left) => Some(Self::Click(*column, *row)),
                    MouseEventKind::ScrollUp => Some(Self::WheelUp(*column, *row)),
                    MouseEventKind::ScrollDown => Some(Self::WheelDown(*column, *row)),
                    _ => None,
                };
            }
            _ => return None,
        };
        if *kind == KeyEventKind::Release {
            return None;
        }
        let control = modifiers.contains(Modifiers::CONTROL);
        Some(match code {
            KeyCode::Char('c' | 'd') if control => Self::Stop,
            KeyCode::Char('l') if control => Self::Redraw,
            KeyCode::Char('u') if control => Self::Clear,
            KeyCode::Char('w') if control => Self::Word,
            // What some terminals send for backspace.
            KeyCode::Char('h') if control => Self::Backspace,
            KeyCode::Char('j' | 'm') if control => Self::Enter,
            KeyCode::Char(_) if control || modifiers.contains(Modifiers::ALT) => return None,
            KeyCode::Char(letter) => Self::Char(*letter),
            KeyCode::Up => Self::Up,
            KeyCode::Down => Self::Down,
            KeyCode::Left => Self::Left,
            KeyCode::Right => Self::Right,
            KeyCode::Tab => Self::Next,
            KeyCode::BackTab => Self::Before,
            KeyCode::Enter => Self::Enter,
            KeyCode::Escape => Self::Escape,
            KeyCode::Backspace => Self::Backspace,
            KeyCode::Delete => Self::Delete,
            KeyCode::Home => Self::Home,
            KeyCode::End => Self::End,
            KeyCode::PageUp => Self::PageUp,
            KeyCode::PageDown => Self::PageDown,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests;
