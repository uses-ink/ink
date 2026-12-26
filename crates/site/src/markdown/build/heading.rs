use model::{Level, Problem};

use super::frame::{Block, Inline};
use super::{Builder, Title};
use crate::markdown::Spot;

impl Builder<'_> {
    /// Closes a heading, which is the title or a part of the text.
    pub(super) fn heading(&mut self, level: Level, text: Vec<Inline>, spot: Spot) {
        let plain = Inline::plain(&text);
        self.named(&text, spot);
        let title = match self.title {
            Title::Opening => true,
            Title::Given(title) => Self::typed(title).eq(Self::typed(&plain)),
            Title::None => false,
        };
        // Pictures alone are no title: a banner stays where it is.
        let words = text.iter().any(|inline| match inline {
            Inline::Picture { .. } | Inline::Break => false,
            Inline::Text(text) => !text.trim().is_empty(),
            _ => true,
        });
        if title && words && self.opens(level) {
            let mut more = false;
            for inline in Inline::deep(&text) {
                match inline {
                    Inline::Note(label) => self.footnotes.lose(*label),
                    Inline::Link { .. } | Inline::Picture { .. } => {}
                    _ => continue,
                }
                more = true;
            }
            if more {
                self.notes.push(spot.note(Problem::TitleMore));
            }
            self.found = Some(plain).filter(|title| !title.trim().is_empty());
            return;
        }
        if self.opens(level) {
            // It counts for those after it, now that it is no title.
            let _ = self.headings.follow(level);
        }
        let anchor = self.headings.anchor(&plain);
        self.block(Block::Heading { level, anchor, text });
    }

    /// A text as it is typed, before its quotes were curled and its dashes drawn.
    fn typed(text: &str) -> impl Iterator<Item = char> + '_ {
        text.trim().chars().flat_map(|letter| {
            let typed = match letter {
                '‘' | '’' => "'",
                '“' | '”' => "\"",
                '\u{2013}' => "--",
                '\u{2014}' => "---",
                '…' => "...",
                _ => "",
            };
            typed.chars().chain(typed.is_empty().then_some(letter))
        })
    }
}
