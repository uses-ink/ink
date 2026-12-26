use std::fmt::{self, Write};

/// Writes text so that a reader sees all of it: characters that steer a terminal or turn a line around come
/// out as their code, line feeds stay. Names and texts of strangers are shown through it.
pub struct Visible<W>(pub W);

impl Visible<String> {
    /// The text as it may be shown.
    #[must_use]
    pub fn of(text: &str) -> String {
        let mut shown = Visible(String::with_capacity(text.len()));
        // Writing to a string never fails.
        let _ = shown.write_str(text);
        shown.0
    }

    /// A name, or anything else that is said within a line: it cannot end that line and say something of its own on the
    /// next.
    #[must_use]
    pub fn line(text: &str) -> String {
        Self::of(text).replace('\n', &'\n'.escape_unicode().to_string())
    }
}

impl<W: Write> Write for Visible<W> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        text.chars().try_for_each(|c| {
            if steers(c) && c != '\n' { write!(self.0, "{}", c.escape_unicode()) } else { self.0.write_char(c) }
        })
    }
}

/// Whether a character moves the cursor, commands a terminal, ends a line, or changes the direction of what follows it.
#[must_use]
pub fn steers(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    use super::Visible;

    #[test]
    fn what_steers_a_terminal_is_shown_as_its_code() {
        assert_eq!(Visible::of("\u{1b}]8;;x\u{7}a\r\u{9b}2J"), "\\u{1b}]8;;x\\u{7}a\\u{d}\\u{9b}2J");
        assert_eq!(Visible::of("\u{202e}gnp.md"), "\\u{202e}gnp.md");
        assert_eq!(Visible::of("a\u{200f}\u{61c}b"), "a\\u{200f}\\u{61c}b");
        assert_eq!(Visible::of("a\u{2028}b\u{2029}"), "a\\u{2028}b\\u{2029}");
        assert_eq!(Visible::of("été\nשלום 🚲"), "été\nשלום 🚲");
        assert_eq!(Visible::line("a\nnote: b"), "a\\u{a}note: b");
    }
}
