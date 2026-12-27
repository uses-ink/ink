//! Lines that name folders and nothing else, where the pictures of those go.

use super::Builder;
use super::bare::Bare;
use super::frame::{Block, Inline};
use crate::markdown::Ref;

impl Builder<'_> {
    /// Whether this line is one, whose folders are then told.
    fn album(line: &mut [Inline]) -> bool {
        let folder = |inline: &Inline| matches!(inline, Inline::Picture { target: Ref::Album { .. }, .. });
        let blank = |inline: &Inline| match inline {
            Inline::Text(text) => text.trim().is_empty(),
            Inline::Break => true,
            _ => false,
        };
        if !line.iter().any(folder) || !line.iter().all(|inline| folder(inline) || blank(inline)) {
            return false;
        }
        for inline in line {
            if let Inline::Picture { target: Ref::Album { lone, .. }, .. } = inline {
                *lone = true;
            }
        }
        true
    }

    /// The text of a paragraph.
    pub(super) fn paragraph(&self, mut line: Vec<Inline>) -> Vec<Inline> {
        Self::album(&mut line);
        self.bare.link(line)
    }

    /// The text of an item with no room around it.
    pub(super) fn loose(bare: &Bare, mut line: Vec<Inline>) -> Block {
        if Self::album(&mut line) { Block::Paragraph(line) } else { Block::Plain(bare.link(line)) }
    }
}
