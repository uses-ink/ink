use icu_properties::CodePointMapData;
use icu_properties::props::{BidiClass, Script};
use model::{Block, Inline, Lang, Link};
use unspliced::keyword::Dir;
use unspliced::{Halt, Out, Renderable, html};

use super::page::tag_of;
use super::words::Words;

/// The way a text reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Flow {
    /// From the left.
    Ltr,
    /// From the right.
    Rtl,
}

impl Flow {
    /// That of a page in `lang`: from the left, unless its script is written from the right.
    #[must_use]
    pub fn of(lang: Option<&Lang>) -> Self {
        let tag = lang.and_then(|lang| icu_locale::LanguageIdentifier::try_from_str(lang.as_str()).ok());
        let rules = icu_locale::LocaleDirectionality::new_common();
        if tag.is_some_and(|tag| rules.is_right_to_left(&tag)) { Self::Rtl } else { Self::Ltr }
    }

    /// That of a text, which is how most of its words begin, and the first of them when as many go each way: a name in
    /// another script at the start of a sentence does not turn it. `None` for a text without letters.
    pub fn read<'a>(texts: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let mut words = texts.into_iter().flat_map(str::split_whitespace).filter_map(Self::begins);
        let first = words.next()?;
        let balance = std::iter::once(first).chain(words).fold(0_isize, |sum, way| match way {
            Self::Ltr => sum.saturating_add(1),
            Self::Rtl => sum.saturating_sub(1),
        });
        Some(match balance.cmp(&0) {
            std::cmp::Ordering::Greater => Self::Ltr,
            std::cmp::Ordering::Less => Self::Rtl,
            std::cmp::Ordering::Equal => first,
        })
    }

    /// The way of the first letter of a word that has one.
    fn begins(word: &str) -> Option<Self> {
        const CLASSES: icu_properties::CodePointMapDataBorrowed<'static, BidiClass> = CodePointMapData::new();
        word.chars().find_map(|letter| match CLASSES.get(letter) {
            BidiClass::LeftToRight => Some(Self::Ltr),
            BidiClass::RightToLeft | BidiClass::ArabicLetter => Some(Self::Rtl),
            _ => None,
        })
    }

    /// The words a block shows, those of the blocks in it included, code and formulas aside.
    pub fn words(block: &Block<Link>) -> impl Iterator<Item = &str> {
        let lines = Block::deep(std::slice::from_ref(block)).flat_map(Block::lines);
        lines.flat_map(Inline::deep).filter_map(|inline| match inline {
            Inline::Text(text) => Some(text.as_str()),
            _ => None,
        })
    }

    /// Whether a text opens in a script a large first letter suits: one with letters that stand alone, which Arabic's
    /// do not, and with a shape for the head of a line, which Hebrew and Japanese have none of.
    pub fn initial<'a>(texts: impl IntoIterator<Item = &'a str>) -> bool {
        const SCRIPTS: icu_properties::CodePointMapDataBorrowed<'static, Script> = CodePointMapData::new();
        let letter = texts.into_iter().flat_map(str::chars).find(|letter| letter.is_alphabetic());
        letter.is_some_and(|letter| {
            let script = SCRIPTS.get(letter);
            [Script::Latin, Script::Greek, Script::Cyrillic, Script::Armenian, Script::Georgian].contains(&script)
        })
    }

    /// Whether a text is still beside a large first letter on the third line, the last such a letter stands on, however
    /// wide the page: on one that is a phone's, it is by far.
    pub fn tall<'a>(texts: impl IntoIterator<Item = &'a str>) -> bool {
        // The one look with such letters has lines of 31rem, 2 of them the letter's. A letter of its text is 0.4rem wide
        // on average, so two lines hold some 145, and more where narrow ones come together.
        const LINES: usize = 160;
        texts.into_iter().flat_map(str::chars).nth(LINES).is_some()
    }

    /// As an attribute says it.
    #[must_use]
    pub fn dir(self) -> Dir {
        match self {
            Self::Ltr => Dir::Ltr,
            Self::Rtl => Dir::Rtl,
        }
    }

    /// What to say of a text that stands in what reads this way: nothing, unless it reads the other.
    pub fn turn<'a>(self, texts: impl IntoIterator<Item = &'a str>) -> Option<Dir> {
        Self::read(texts).filter(|own| *own != self).map(Self::dir)
    }
}

/// How a part of a page reads: which way, and in what language. What stands in a row of it and differs is set apart
/// there, so the row stays where the page puts it.
#[derive(Debug, Clone, Copy)]
pub struct Voice<'a> {
    pub flow: Flow,
    pub lang: Option<&'a Lang>,
    /// Whether the element around says it is ink's language, so what is not says its own.
    pub within: bool,
}

impl<'a> Voice<'a> {
    #[must_use]
    pub fn of(lang: Option<&'a Lang>) -> Self {
        Self { flow: Flow::of(lang), lang, within: false }
    }

    /// A writer's words in a row, written in `own` when that is not this part's language: a title, a description.
    pub fn writer<'b, T: Renderable>(self, text: &str, own: Option<&'b Lang>, inner: T) -> Run<'b, T>
    where
        'a: 'b,
    {
        let said = if self.within { own.or(self.lang) } else { own.filter(|own| Some(*own) != self.lang) };
        let lang = tag_of(said);
        let flow = Flow::read([text]).unwrap_or_else(|| Flow::of(own.or(self.lang)));
        let apart = (lang.is_some() || flow != self.flow).then(|| (lang, flow.dir()));
        Run { apart, inner }
    }

    /// Words of ink's own, which say their language where the page has one ink does not speak.
    pub fn ink<T: Renderable>(self, words: &Words, inner: T) -> Run<'static, T> {
        let apart = match self.declared(words) {
            Some(_) if self.within => (self.flow == Flow::Rtl).then_some((None, Dir::Ltr)),
            lang => lang.map(|lang| (Some(lang), Dir::Ltr)),
        };
        Run { apart, inner }
    }

    /// The language of ink's words, where the page is in one ink does not speak.
    fn declared(self, words: &Words) -> Option<unspliced::Lang<'static>> {
        let foreign = self.lang.is_some_and(|lang| !words.speaks(lang));
        foreign.then(|| unspliced::Lang::new(words.tongue.into()))
    }

    /// For an element that ink's words name: the language it says it is in, so the name is read as that, and how what
    /// stands in it reads.
    pub fn labelled(self, words: &Words) -> (Option<unspliced::Lang<'static>>, Self) {
        let lang = self.declared(words);
        (lang, Self { within: lang.is_some(), ..self })
    }
}

/// Text in a row, isolated when it is not as its surroundings are.
pub struct Run<'a, T> {
    apart: Option<(Option<unspliced::Lang<'a>>, Dir)>,
    inner: T,
}

impl<T: Renderable> Renderable for Run<'_, T> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        match &self.apart {
            Some((lang, dir)) => html! { bdi lang=[*lang] dir=(*dir) { (&self.inner) } }.render_to(out),
            None => self.inner.render_to(out),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Flow;

    #[test]
    fn most_words_say_which_way_a_text_reads() {
        let read = |text| Flow::read([text]);
        assert_eq!(read("فاطمة wrote this in the spring"), Some(Flow::Ltr));
        assert_eq!(read("iPhone هو هاتف من شركة Apple"), Some(Flow::Rtl));
        assert_eq!(read("שלום world"), Some(Flow::Rtl));
        assert_eq!(read("2026: 10 %"), None);
        for (text, large) in [
            ("2026 was long", true),
            ("Ἦν", true),
            ("\u{201c}Жил", true),
            ("مرحبا", false),
            ("שלום", false),
            ("こんにちは", false),
            ("42", false),
        ] {
            assert_eq!(Flow::initial([text]), large, "{text}");
        }
    }

    #[test]
    fn a_large_letter_needs_three_lines_beside_it() {
        assert!(!Flow::tall(["Serves 4, takes 40 minutes."]));
        assert!(!Flow::tall(["Two lines of the widest page. ".repeat(5).as_str()]));
        assert!(Flow::tall(["Three lines ", "in parts. ".repeat(15).as_str()]));
    }
}
