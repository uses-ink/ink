use look::{Palette, Poster};
use model::Card;
use store::{Encoders, Feed, Recipe};

/// How a card is made: what it says, and all its look decides.
#[derive(Debug, Clone, Copy)]
pub struct Sheet<'a>(pub &'a Card);

impl Sheet<'_> {
    /// What sets the words, draws them and encodes the picture.
    pub const ENCODERS: Encoders =
        Encoders { crates: &["png", "parley", "vello_cpu", "wuff"], locked: "00da9a0c1597970c" };
}

impl Recipe for Sheet<'_> {
    const KIND: &'static str = "card";
    const FORMAT: u32 = 4;

    fn encoders(&self) -> Encoders {
        Self::ENCODERS
    }

    fn feed(&self, feed: &mut Feed) {
        let Card { title, name, look } = self.0;
        let Poster { fonts, weight, axes, before, palette: Palette { ground, text, faint } } = Poster::of(*look);
        feed.text(title).text(name).text(before).number(weight.to_bits().into());
        for font in fonts {
            feed.text(font.route().as_str());
        }
        for (axis, value) in axes {
            feed.bytes(axis).number(value.to_bits().into());
        }
        feed.bytes(&ground).bytes(&text).bytes(&faint);
    }
}
