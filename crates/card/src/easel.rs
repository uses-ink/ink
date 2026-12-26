use std::iter;

use look::Poster;
use model::Card;
use parley::Layout;

use crate::board::Board;
use crate::inks::Inks;
use crate::words::{Setter, Words};

/// A drawing that stands beside the words of a card: its filled shapes, the first at the back, each a path as SVG
/// writes it, and its colour.
#[derive(Debug, Clone, Copy)]
pub struct Figure<'a>(pub &'a [(&'a str, [u8; 3])]);

/// The words of a card that cannot be set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lack {
    /// The site's name, which every card of the site has.
    Name,
    /// The page's title.
    Title,
}

/// Draws cards, and holds on to the fonts it unpacked for the next.
#[derive(Default)]
pub struct Easel {
    setter: Setter,
    board: Board,
}

impl Easel {
    /// The space around the words.
    const EDGE: u16 = 80;
    /// The size of the site's name.
    const NAME: f32 = 34.0;
    /// How bold it is.
    const LIGHT: f32 = 500.0;
    /// How tall a figure is.
    const TALL: f64 = 330.0;
    /// The sizes of a title, the largest it fits in being its own.
    const SIZES: [f32; 5] = [112.0, 96.0, 80.0, 66.0, 54.0];

    /// One with these fonts.
    pub(crate) fn with(setter: Setter) -> Self {
        Self { setter, board: Board::default() }
    }

    /// The PNG of a card; `None` when the fonts of its look lack a letter of it.
    pub fn draw(&mut self, card: &Card) -> Option<Vec<u8>> {
        self.set(card, None)
    }

    /// What of a card no font of its look can set, which leaves it undrawn: found without drawing it.
    pub fn lacks(&mut self, card: &Card) -> Option<Lack> {
        let poster = Poster::of(card.look);
        if self.setter.legible(&poster, &card.name).is_none() {
            return Some(Lack::Name);
        }
        self.setter.legible(&poster, &card.title).is_none().then_some(Lack::Title)
    }

    /// The same with a figure in its lower right corner, which the title keeps clear of.
    pub fn draw_beside(&mut self, card: &Card, figure: Figure<'_>) -> Option<Vec<u8>> {
        self.set(card, Some(figure))
    }

    fn set(&mut self, card: &Card, figure: Option<Figure<'_>>) -> Option<Vec<u8>> {
        let poster = Poster::of(card.look);
        let (width, height) = Card::SIZE;
        let (edge, high) = (f32::from(Self::EDGE), f32::from(height));
        let across = edge.mul_add(-2.0, f32::from(width));
        self.board.clear();
        let (mut free, mut below) = (edge.mul_add(-2.0, high), 0.0);
        let [name, title] = [&card.name, &card.title].map(|text| self.setter.legible(&poster, text));
        let (name, title) = (name?, title?);
        if card.title != card.name {
            // One line of it, however long it is.
            let words = Words { text: &name, size: Self::NAME, weight: Self::LIGHT, width: across, broken: true };
            let name = self.fitting(&poster, words, Self::NAME * 1.5)?;
            self.board.write(&name, poster.palette.faint, (edge, edge))?;
            free -= name.height() + edge / 2.0;
            below = edge.mul_add(1.25, name.height());
        }
        let title: String = iter::once(poster.before).chain([&*title]).collect();
        let taken = figure.map_or(0.0, |figure| self.board.stand(figure, Self::TALL, Self::EDGE));
        let title = self.title(&poster, &title, across - taken, free)?;
        let top = high - edge - title.height();
        self.board.write(&title, poster.palette.text, (edge, top))?;
        // A figure has colours of its own.
        match figure {
            Some(_) => Inks::all(self.board.on(Some(poster.palette.ground))),
            None => Inks::of(&poster.palette).few(self.board.on(None), below),
        }
    }

    /// A title as large as it can be in so much room.
    fn title(&mut self, poster: &Poster, text: &str, width: f32, height: f32) -> Option<Layout<()>> {
        let words = |size| Words { text, size, weight: poster.weight, width, broken: false };
        for size in Self::SIZES {
            let layout = self.setter.set(poster, words(size))?;
            if layout.width() <= width && layout.height() <= height {
                return Some(layout);
            }
        }
        let [.., least] = Self::SIZES;
        self.fitting(poster, Words { broken: true, ..words(least) }, height)
    }

    /// The words that fit in so much height, and an ellipsis when that is not all.
    fn fitting(&mut self, poster: &Poster, words: Words<'_>, height: f32) -> Option<Layout<()>> {
        let layout = self.setter.set(poster, words)?;
        if layout.height() <= height {
            return Some(layout);
        }
        let mut below = 0.0;
        let fit = layout.lines().take_while(|line| {
            below += line.metrics().line_height;
            below <= height
        });
        let mut end = fit.last()?.text_range().end;
        loop {
            // The last word gives way to the ellipsis, or the last letter where there is but one.
            let kept = words.text.get(..end)?.trim_end();
            let shorter =
                kept.rfind(char::is_whitespace).or_else(|| kept.char_indices().next_back().map(|(at, _)| at))?;
            let cut: String = [kept.get(..shorter)?.trim_end(), "\u{2026}"].concat();
            let layout = self.setter.set(poster, Words { text: &cut, ..words })?;
            if layout.height() <= height {
                return Some(layout);
            }
            end = shorter;
        }
    }
}

#[cfg(test)]
mod tests;
