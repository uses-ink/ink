use model::Token;
use syntect::util::LinesWithEndings;

use super::cut::Cut;

/// What a terminal shows: commands after a prompt, and what they print, which is no code.
pub struct Session;

impl Session {
    const PROMPT: &'static str = "$ ";

    /// Whether this is one, and not a script: no command is called `$`.
    pub fn is(text: &str) -> bool {
        text.lines().any(|line| line.starts_with(Self::PROMPT))
    }

    pub fn read(text: &str, cut: &mut Cut) {
        // Whether the command goes on in the next line.
        let mut open = false;
        for line in LinesWithEndings::from(text) {
            let typed = line.strip_prefix(Self::PROMPT);
            if typed.is_some() {
                cut.afresh();
                cut.push(Some(Token::Comment), Self::PROMPT);
            } else if !open {
                cut.push(None, line);
                continue;
            }
            cut.line(typed.unwrap_or(line));
            // Two are one that is meant as it is.
            open = line.trim_end().chars().rev().take_while(|&c| c == '\\').count() % 2 == 1;
        }
    }
}
