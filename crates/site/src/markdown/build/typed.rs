use model::Mark;

use super::Builder;
use super::frame::Inline;
use crate::markdown::Spot;
use crate::markdown::markup::Markup;

/// Marked words that a tag began and none ended yet.
pub struct Typed {
    mark: Mark,
    name: String,
    spot: Spot,
    /// How many frames were open around it.
    frames: usize,
    /// How much was said in the last of them before it.
    pub at: usize,
}

impl Builder<'_> {
    /// Takes a tag in a line.
    pub(super) fn tag(&mut self, html: &str, spot: Spot) {
        match Markup::tag(html) {
            Markup::Break => self.inline(Inline::Break),
            Markup::Opens(_) if self.open >= self.depth => self.deep(spot),
            Markup::Opens(mark) => {
                let (name, frames) = (html.trim_matches(['<', '>', ' ']).to_owned(), self.frames.len());
                let Some(at) = self.line().map(|line| line.len()) else { return };
                self.open += 1;
                self.typed.push(Typed { mark, name, spot, frames, at });
            }
            Markup::Closes(mark) => {
                let here = |typed: &Typed| typed.frames == self.frames.len() && typed.mark == mark;
                let Some(open) = self.typed.iter().rposition(here) else { return };
                self.untyped(open + 1);
                let Some(Typed { at, .. }) = self.typed.pop() else { return };
                self.open -= 1;
                if let Some(line) = self.line().filter(|line| at < line.len()) {
                    let words = line.split_off(at);
                    line.push(Inline::Marked(mark, words));
                }
            }
            piece => self.lost.add(piece, spot),
        }
    }

    /// Whether what comes now is the first after such a tag, and no more of the words before it.
    pub(super) fn begins(&self, said: usize) -> bool {
        self.typed.last().is_some_and(|typed| typed.at == said && typed.frames == self.frames.len())
    }

    /// Takes back those that nothing can end any more, as their frame has.
    pub(super) fn ended(&mut self) {
        let kept = self.typed.iter().position(|typed| typed.frames > self.frames.len());
        self.untyped(kept.unwrap_or(self.typed.len()));
    }

    /// Takes back all from this one on: they marked nothing.
    fn untyped(&mut self, from: usize) {
        for typed in self.typed.drain(from..) {
            self.open -= 1;
            self.lost.add(Markup::Lost(&typed.name), typed.spot);
        }
    }
}
