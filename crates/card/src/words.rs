use std::borrow::Cow;
use std::collections::BTreeSet;

use icu_properties::CodePointSetData;
use icu_properties::props::{EmojiModifier, ExtendedPictographic, RegionalIndicator};
use look::{Font, Poster};
use model::Look;
use parley::fontique::{Blob, Collection, CollectionOptions, FontInfoOverride};
use parley::{
    FontContext, FontFamily, FontFamilyName, FontVariation, FontVariations, FontWeight, Layout, LayoutContext,
    LineHeight, OverflowWrap, PositionedLayoutItem, StyleProperty,
};

use crate::Easel;

/// What sets words in the fonts of the looks, and in no others: a card is the same wherever it is made.
#[derive(Clone)]
pub struct Setter {
    fonts: FontContext,
    room: LayoutContext<()>,
}

/// Words to be set in one size.
#[derive(Clone, Copy)]
pub(crate) struct Words<'a> {
    pub text: &'a str,
    pub size: f32,
    /// How bold.
    pub weight: f32,
    /// The widest a line may be.
    pub width: f32,
    /// Whether a word that is wider is broken.
    pub broken: bool,
}

impl Default for Setter {
    fn default() -> Self {
        let collection = Collection::new(CollectionOptions { shared: false, system_fonts: false });
        Self { fonts: FontContext { collection, ..FontContext::default() }, room: LayoutContext::new() }
    }
}

impl Setter {
    /// The height of a line, in sizes of its letters.
    const LEADING: f32 = 1.12;

    /// Unpacks a font that is not there yet. Whether it is there.
    fn load(&mut self, font: &Font) -> bool {
        if self.fonts.collection.family_id(font.name).is_some() {
            return true;
        }
        let Ok(bytes) = wuff::decompress_woff2(font.bytes) else { return false };
        let named = FontInfoOverride { family_name: Some(font.name), ..FontInfoOverride::default() };
        !self.fonts.collection.register_fonts(Blob::from(bytes), Some(named)).is_empty()
    }

    /// One that has unpacked what most cards in these looks need.
    #[must_use]
    pub fn of(looks: &BTreeSet<Look>) -> Self {
        let mut setter = Self::default();
        for look in looks {
            // One that is broken is met again by who sets words in it.
            let _ = Poster::of(*look).fonts.first().is_some_and(|font| setter.load(font));
        }
        setter
    }

    /// An easel that has these fonts from the start.
    #[must_use]
    pub fn easel(&self) -> Easel {
        Easel::with(self.clone())
    }

    /// What of a text the fonts can set: all of it, or all but its pictographs, which a link does not miss. `None`
    /// when words would be lost.
    pub fn legible<'t>(&mut self, poster: &Poster, text: &'t str) -> Option<Cow<'t, str>> {
        let plain = Words { text, size: 16.0, weight: poster.weight, width: f32::MAX, broken: false };
        if self.set(poster, plain).is_some() {
            return Some(text.into());
        }
        let kept: String = text.chars().filter(|letter| !Self::pictures(*letter)).collect();
        let kept = kept.split_whitespace().collect::<Vec<_>>().join(" ");
        let words = !kept.is_empty() && self.set(poster, Words { text: &kept, ..plain }).is_some();
        words.then(|| kept.into())
    }

    /// Whether a character is a picture, or one of those that join and colour them.
    fn pictures(letter: char) -> bool {
        CodePointSetData::new::<ExtendedPictographic>().contains(letter)
            || CodePointSetData::new::<EmojiModifier>().contains(letter)
            || CodePointSetData::new::<RegionalIndicator>().contains(letter)
            || matches!(letter, '\u{200d}' | '\u{20e3}' | '\u{fe0f}')
    }

    /// The words in lines; `None` when the fonts lack one of their letters. The first font has all of most titles, so one
    /// more is unpacked only when those before it lack something.
    pub(crate) fn set(&mut self, poster: &Poster, words: Words<'_>) -> Option<Layout<()>> {
        (1..=poster.fonts.len()).find_map(|first| self.within(poster.fonts.get(..first)?, poster, words))
    }

    /// The same in these fonts alone.
    fn within(&mut self, fonts: &[Font], poster: &Poster, words: Words<'_>) -> Option<Layout<()>> {
        if !fonts.iter().all(|font| self.load(font)) {
            return None;
        }
        let families: Vec<_> = fonts.iter().map(|font| FontFamilyName::named(font.name)).collect();
        let axes: Vec<_> = poster
            .axes
            .iter()
            .map(|(axis, value)| FontVariation::new(parley::setting::Tag::new(axis), *value))
            .collect();
        let mut builder = self.room.ranged_builder(&mut self.fonts, words.text, 1.0, false);
        builder.push_default(StyleProperty::FontFamily(FontFamily::List(Cow::Owned(families))));
        builder.push_default(StyleProperty::FontSize(words.size));
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(words.weight)));
        builder.push_default(StyleProperty::FontVariations(FontVariations::List(Cow::Owned(axes))));
        builder.push_default(LineHeight::FontSizeRelative(Self::LEADING));
        let wrap = if words.broken { OverflowWrap::Anywhere } else { OverflowWrap::Normal };
        builder.push_default(StyleProperty::OverflowWrap(wrap));
        let mut layout = builder.build(words.text);
        layout.break_all_lines(Some(words.width));
        let whole = layout.lines().flat_map(|line| line.items()).all(|item| match item {
            PositionedLayoutItem::GlyphRun(run) => run.glyphs().all(|glyph| glyph.id != 0),
            PositionedLayoutItem::InlineBox(_) => true,
        });
        whole.then_some(layout)
    }
}
