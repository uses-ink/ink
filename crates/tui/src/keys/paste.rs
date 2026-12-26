//! What a terminal sends between the marks of a paste, which is text someone has and never keys they pressed: pasted
//! into a list, `d` then `y` would delete a file.

use super::Key;

/// What has been seen of the marks, and of what is between them.
#[derive(Debug, Default)]
pub struct Paste {
    /// Inside a paste, what was pasted so far.
    held: Option<Vec<u8>>,
    /// How many bytes of the mark that is waited for have come.
    matched: usize,
}

/// What one byte is.
#[derive(Debug, PartialEq, Eq)]
pub enum Took {
    /// A byte of keys that were pressed.
    Pressed,
    /// It is part of a paste.
    Kept,
    /// The mark that opens a paste ends here: what of it was read as keys is nothing.
    Began,
    /// The paste is over, with these letters in it.
    Pasted(Vec<Key>),
}

impl Paste {
    const OPEN: &[u8] = b"\x1b[200~";
    const CLOSE: &[u8] = b"\x1b[201~";
    /// No answer has more letters, each of which is four bytes at most. What comes after is dropped.
    const MOST: usize = 4 * crate::tui::Mode::LONGEST;

    /// Ends a paste that is under way, with nothing of it; `false` when there is none.
    pub fn abandon(&mut self) -> bool {
        self.matched = 0;
        self.held.take().is_some()
    }

    pub fn take(&mut self, byte: u8) -> Took {
        let mark = if self.held.is_some() { Self::CLOSE } else { Self::OPEN };
        self.matched = if mark.get(self.matched) == Some(&byte) {
            self.matched + 1
        } else {
            // A mark has one escape, at its start.
            usize::from(byte == 0x1b)
        };
        let whole = self.matched == mark.len();
        if whole {
            self.matched = 0;
        }
        let Some(held) = &mut self.held else {
            if !whole {
                return Took::Pressed;
            }
            self.held = Some(Vec::new());
            return Took::Began;
        };
        if held.len() < Self::MOST + Self::CLOSE.len() {
            held.push(byte);
        }
        if !whole {
            return Took::Kept;
        }
        let mut text = self.held.take().unwrap_or_default();
        // The closing mark is at the end, unless there was no room left for it.
        let marked = text.windows(Self::CLOSE.len()).position(|part| part == Self::CLOSE);
        text.truncate(marked.unwrap_or(Self::MOST).min(Self::MOST));
        let text = String::from_utf8_lossy(&text);
        Took::Pasted(text.chars().filter(|letter| !letter.is_control()).map(Key::Pasted).collect())
    }
}
