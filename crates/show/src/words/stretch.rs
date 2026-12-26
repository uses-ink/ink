use super::{Line, Words};
use crate::style::Tone;
use crate::wrap::Stretch;

impl Line {
    /// Adds words at the end, to those before them where they look the same.
    pub(crate) fn push(&mut self, words: Words) {
        match self.0.last_mut().filter(|last| (last.tone, &last.to) == (words.tone, &words.to)) {
            Some(last) => last.text.to_mut().push_str(&words.text),
            None => self.0.push(words),
        }
    }

    /// Its words, to be broken into rows. What stands out may be a command or an address, so it stays whole, and so does
    /// each word.
    pub(crate) fn stretches(&self) -> Vec<Stretch<Words>> {
        let mut stretches = Vec::new();
        for words in &self.0 {
            let look = words.saying(String::new());
            let stretch = |text: &str| Stretch { x: 0, text: text.to_owned(), look: look.clone(), whole: true };
            match words.tone {
                Some(Tone::Strong) => stretches.push(stretch(&words.text)),
                _ => stretches.extend(words.text.split_inclusive(' ').map(stretch)),
            }
        }
        stretches
    }
}
