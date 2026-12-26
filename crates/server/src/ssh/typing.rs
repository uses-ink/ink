/// A line someone types into a terminal that shows nothing by itself: what they pressed goes in, what is to be shown
/// comes out. Answers here are names and invites, so only plain characters count.
#[derive(Debug, Default)]
pub struct Typing {
    line: String,
    key: Key,
    /// Whether the last byte was a return, which a pasted line may have with a line feed.
    after: bool,
}

/// Where in a key that is sent as several bytes, such as an arrow, it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Key {
    #[default]
    None,
    /// After the escape byte.
    Escape,
    /// In what follows `ESC [` or `ESC O`.
    Inside,
}

/// What one byte came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typed {
    /// Nothing to show.
    Nothing,
    /// A character more.
    More(char),
    /// This many characters fewer.
    Less(usize),
    /// The line is done.
    Line(String),
    /// They want to go.
    Leave,
}

impl Typing {
    /// The most characters of a line: more than any answer has.
    const LONGEST: usize = 100;

    /// Takes one byte.
    pub fn press(&mut self, byte: u8) -> Typed {
        if std::mem::take(&mut self.after) && byte == b'\n' {
            return Typed::Nothing;
        }
        match (self.key, byte) {
            (Key::Escape, b'[' | b'O') => self.key = Key::Inside,
            // A final byte ends it, and so does whatever has no place in it.
            (Key::Inside, b' '..=b'?') => {}
            (Key::Escape | Key::Inside, _) => self.key = Key::None,
            (Key::None, 0x1b) => self.key = Key::Escape,
            (Key::None, b'\r' | b'\n') => {
                self.after = byte == b'\r';
                return Typed::Line(std::mem::take(&mut self.line));
            }
            // Ctrl-C, and Ctrl-D on an empty line.
            (Key::None, 0x03) => return Typed::Leave,
            (Key::None, 0x04) if self.line.is_empty() => return Typed::Leave,
            // Backspace, as terminals send it either way.
            (Key::None, 0x08 | 0x7f) => return if self.line.pop().is_some() { Typed::Less(1) } else { Typed::Nothing },
            // Ctrl-U clears the line.
            (Key::None, 0x15) => return Typed::Less(std::mem::take(&mut self.line).len()),
            (Key::None, b' '..=b'~') if self.line.len() < Self::LONGEST => {
                self.line.push(char::from(byte));
                return Typed::More(char::from(byte));
            }
            (Key::None, _) => {}
        }
        Typed::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::{Typed, Typing};

    fn lines(keys: &[u8]) -> Vec<String> {
        let mut typing = Typing::default();
        let typed = keys.iter().map(|&byte| typing.press(byte));
        typed.filter_map(|typed| if let Typed::Line(line) = typed { Some(line) } else { None }).collect()
    }

    #[test]
    fn a_line_is_what_was_left_of_it_when_enter_was_pressed() {
        assert_eq!(lines(b"wren\rmira\r"), ["wren", "mira"]);
        assert_eq!(lines(b"wren\r\nmira\r\n"), ["wren", "mira"], "one end of a line, not two");
        assert_eq!(lines(b"wrem\x7fn\r"), ["wren"]);
        assert_eq!(lines(b"\x7f\x7fwren\r"), ["wren"]);
        assert_eq!(lines(b"nobody\x15wren\r"), ["wren"]);
        assert_eq!(lines(b"wr\x1b[D\x1b[1;5C\x1bOPen\r"), ["wren"], "arrows and function keys type nothing");
        assert_eq!(lines("wr\u{e9}en\x07\r".as_bytes()), ["wren"]);
        assert_eq!(lines(&[b"a".repeat(500), b"\r".to_vec()].concat()), ["a".repeat(100)]);
    }

    #[test]
    fn one_may_leave() {
        let mut typing = Typing::default();
        assert_eq!(typing.press(0x04), Typed::Leave);
        assert_eq!(typing.press(b'a'), Typed::More('a'));
        assert_eq!(typing.press(0x04), Typed::Nothing);
        assert_eq!(typing.press(0x03), Typed::Leave);
    }
}
