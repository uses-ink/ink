mod paste;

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
}

impl Keys {
    /// No key is longer.
    const LONGEST: usize = 256;

    /// The keys in these bytes. A terminal sends each key whole, so an escape at the end is the key of that name.
    pub fn read(&mut self, bytes: &[u8]) -> Vec<Key> {
        let mut keys = Vec::new();
        for (nth, &byte) in bytes.iter().enumerate() {
            match self.paste.take(byte) {
                Took::Pressed => {
                    self.parser.parse(&[byte], nth + 1 < bytes.len());
                    self.held += 1;
                    while let Some(event) = self.parser.pop() {
                        self.held = 0;
                        keys.extend(Key::of(&event));
                    }
                    if self.held > Self::LONGEST {
                        (self.parser, self.held) = (Parser::default(), 0);
                    }
                }
                // What it held of the mark is no key.
                Took::Began => (self.parser, self.held) = (Parser::default(), 0),
                Took::Kept => {}
                Took::Pasted(letters) => keys.extend(letters),
            }
        }
        keys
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
mod tests {
    use super::{Key, Keys};

    #[test]
    fn a_key_is_read_however_a_terminal_sends_it() {
        let read = |bytes: &[u8]| Keys::default().read(bytes);
        assert_eq!(read(b"\x1b[A\x1bOB\x1b[C\x1b[D"), [Key::Up, Key::Down, Key::Right, Key::Left]);
        assert_eq!(read(b"q\r\x7f\t\x1b[Z"), [Key::Char('q'), Key::Enter, Key::Backspace, Key::Next, Key::Before]);
        assert_eq!(read(b"\x1b"), [Key::Escape]);
        assert_eq!(read(b"\x03\x04"), [Key::Stop, Key::Stop]);
        assert_eq!(read(b"\x0c"), [Key::Redraw]);
        assert_eq!(read(b"\x15\x17"), [Key::Clear, Key::Word]);
        // The letters that mean something with control are letters without it.
        assert_eq!(read(b"cduwhjm"), "cduwhjm".chars().map(Key::Char).collect::<Vec<_>>());
        assert_eq!(read(b"\x08\x0a"), [Key::Backspace, Key::Enter]);
        assert_eq!(read(b"\x01\x1bx"), [], "control or alt with another letter does nothing");
        assert_eq!(read("\u{e9}".as_bytes()), [Key::Char('\u{e9}')]);
        assert_eq!(read(b"\x1b[<0;3;2M\x1b[<0;3;2m\x1b[<65;1;1M"), [Key::Click(2, 1), Key::WheelDown(0, 0)]);
        assert_eq!(read(b"\x1b[3~\x1b[5~\x1b[6~"), [Key::Delete, Key::PageUp, Key::PageDown]);
    }

    #[test]
    fn what_is_pasted_is_no_key_however_it_comes() {
        let pasted = |text: &str| text.chars().map(Key::Pasted).collect::<Vec<_>>();
        let mut keys = Keys::default();
        assert_eq!(
            keys.read(b"a\x1b[200~dy\r\n\x1b[Aq\x1b[201~b"),
            [vec![Key::Char('a')], pasted("dy[Aq"), vec![Key::Char('b')]].concat()
        );
        // Cut anywhere, as a slow line cuts it, and longer than any key.
        let long = "dy".repeat(2000);
        let sent = format!("\x1b[200~{long}\x1b[201~");
        let seen: Vec<Key> = sent.as_bytes().chunks(3).flat_map(|part| keys.read(part)).collect();
        assert!(seen.iter().all(|key| matches!(key, Key::Pasted(_))) && seen.len() == 1600, "{}", seen.len());
        assert_eq!(keys.read(b"q"), [Key::Char('q')]);
    }

    #[test]
    fn what_never_ends_is_dropped() {
        for start in [&b"\x1b[1"[..], b"\x1b]"] {
            let mut keys = Keys::default();
            keys.read(start);
            for _ in 0..200 {
                keys.read(b"1;1;1;1;");
            }
            assert!(keys.held <= Keys::LONGEST);
            let mut seen = keys.read(b"\x07");
            seen.extend(keys.read(b"q"));
            assert_eq!(seen.last(), Some(&Key::Char('q')));
        }
    }

    #[test]
    fn what_no_key_sends_is_nothing_and_what_comes_after_is_read() {
        let mut keys = Keys::default();
        assert_eq!(keys.read(b"\x1b[200;9;9Z\xff\xfe").iter().filter(|key| **key == Key::Stop).count(), 0);
        assert_eq!(keys.read(b"q").last(), Some(&Key::Char('q')));
    }
}
