//! What other programs write above a heading or a quote, which shows as typed here: the writer is told.

use std::ops::Range;

use model::{Foreign, Problem};
use winnow::ascii::multispace1;
use winnow::combinator::{alt, delimited, eof, opt};
use winnow::token::{one_of, take_till, take_until};
use winnow::{ModalResult, Parser};

use super::Builder;
use super::frame::Inline;
use crate::markdown::Spot;

impl Builder<'_> {
    /// Notes a heading that ends in a name for itself, `## Gears {#teeth}`, as Hugo and Jekyll have it.
    pub(super) fn named(&mut self, heading: &[Inline], spot: Spot) {
        let Some(Inline::Text(text)) = heading.last() else { return };
        let name = delimited("{#", take_till(1.., [' ', '{', '}']), '}');
        let mut ends = (take_until(0.., "{#"), name, eof);
        let found: ModalResult<(&str, &str, &str)> = ends.parse_next(&mut text.trim_end());
        if found.is_ok() {
            self.notes.push(spot.note(Problem::MarkdownForeign(Foreign::Anchor)));
        }
    }

    /// Notes a quote that opens as a callout and is none: a title beside the word, a fold mark, or another word, as
    /// Obsidian has them. A quote in it speaks for itself.
    pub(super) fn called(&mut self, range: Range<usize>, spot: Spot) {
        let Some(quoted) = self.source.text.get(range).and_then(|text| text.trim_start().strip_prefix('>')) else {
            return;
        };
        let word = delimited("[!", take_till(1.., ['[', ']', '\n']), ']');
        // What stands right behind it makes a link of it.
        let mut opens = (word, opt(one_of(['+', '-'])), alt((multispace1, eof)));
        let found: ModalResult<(&str, Option<char>, &str)> = opens.parse_next(&mut quoted.trim_start());
        if found.is_ok() {
            self.notes.push(spot.note(Problem::MarkdownForeign(Foreign::Callout)));
        }
    }
}
