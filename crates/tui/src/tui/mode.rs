use show::Line;
use tui_input::{Input, InputRequest};

use super::Did;
use crate::keys::Key;

/// What keys are for just now.
#[derive(Debug)]
pub enum Mode {
    /// Moving around.
    Look,
    /// Typing an answer.
    Ask(Line, Input),
    /// Typing what is looked for, while the page shows what is found.
    Find(Input),
    /// Typing what is searched for in a text, which is shown where it is.
    Seek(Input),
    /// Saying yes or no.
    Sure(Line),
    /// Reading what every key does; how far down.
    Legend(usize),
}

impl Mode {
    /// The most letters of an answer.
    pub const LONGEST: usize = 400;

    pub fn ask(question: Line, text: &str) -> Self {
        Self::Ask(question, Input::new(text.to_owned()))
    }

    /// What a key comes to here; none when it is for moving around. A question that is answered is gone.
    pub fn press(&mut self, key: Key) -> Option<Did> {
        let done = match self {
            // Seeking and the legend are about what is seen, which whoever has them knows.
            Self::Look | Self::Seek(_) | Self::Legend(_) => return None,
            // What was pasted answers nothing.
            Self::Sure(_) if matches!(key, Key::Pasted(_)) => return Some(Did::Nothing),
            Self::Sure(_) => match key {
                Key::Char('y' | 'Y') => Did::Sure,
                // Enter is what one presses without reading.
                Key::Enter => return Some(Did::Nothing),
                _ => Did::Dropped,
            },
            Self::Find(input) => match key {
                Key::Up | Key::Down | Key::PageUp | Key::PageDown => return None,
                Key::Enter => Did::Nothing,
                Key::Escape => Did::Find(String::new()),
                key => {
                    let Some(change) = Self::change(key, input) else { return Some(Did::Nothing) };
                    let changed = input.handle(change).is_some_and(|change| change.value);
                    return Some(if changed { Did::Find(input.value().to_owned()) } else { Did::Nothing });
                }
            },
            Self::Ask(_, input) => match key {
                Key::Escape => Did::Dropped,
                Key::Enter => Did::Gave(input.value().trim().to_owned()),
                key => {
                    if let Some(change) = Self::change(key, input) {
                        input.handle(change);
                    }
                    return Some(Did::Nothing);
                }
            },
        };
        *self = Self::Look;
        Some(done)
    }

    pub fn change(key: Key, input: &Input) -> Option<InputRequest> {
        Some(match key {
            Key::Char(letter) | Key::Pasted(letter) if input.value().chars().count() < Self::LONGEST => {
                InputRequest::InsertChar(letter)
            }
            Key::Backspace => InputRequest::DeletePrevChar,
            Key::Delete => InputRequest::DeleteNextChar,
            Key::Left => InputRequest::GoToPrevChar,
            Key::Right => InputRequest::GoToNextChar,
            Key::Home => InputRequest::GoToStart,
            Key::End => InputRequest::GoToEnd,
            Key::Clear => InputRequest::DeleteLine,
            Key::Word => InputRequest::DeletePrevWord,
            _ => return None,
        })
    }
}
