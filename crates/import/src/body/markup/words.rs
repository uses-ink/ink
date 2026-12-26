use std::fmt;

/// Words that mean only themselves, as markdown writes them.
#[derive(Debug, Clone, Copy)]
pub struct Words<'a>(pub &'a str);

impl Words<'_> {
    /// Signs that mark something wherever they are.
    const SIGNS: &'static str = "\\`*[]<$~^|";

    /// The same as the start of a paragraph, where more signs mean something.
    pub fn opening(text: &str) -> String {
        let digits = text.trim_start_matches(|c: char| c.is_ascii_digit());
        let numbered = digits.len() < text.len() && digits.starts_with(['.', ')']);
        if numbered {
            let number = text.len() - digits.len();
            return format!("{}\\{digits}", text.get(..number).unwrap_or_default());
        }
        let escaped = text.starts_with(['#', '+', '-', '>', '=', ':']);
        if escaped { format!("\\{text}") } else { text.to_owned() }
    }
}

impl fmt::Display for Words<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for word in self.0.split_inclusive(char::is_whitespace) {
            // An address is a link as it is, and a backslash would be a part of it.
            if word.contains("://") {
                f.write_str(word)?;
                continue;
            }
            let mut before = ' ';
            let mut signs = word.chars().peekable();
            while let Some(sign) = signs.next() {
                let after = signs.peek().copied().unwrap_or(' ');
                let inside = before.is_alphanumeric() && after.is_alphanumeric();
                match sign {
                    '&' if word.contains(';') => f.write_str("&amp;")?,
                    '_' if inside => f.write_str("_")?,
                    '_' => f.write_str("\\_")?,
                    sign if Self::SIGNS.contains(sign) => write!(f, "\\{sign}")?,
                    sign => write!(f, "{sign}")?,
                }
                before = sign;
            }
        }
        Ok(())
    }
}
