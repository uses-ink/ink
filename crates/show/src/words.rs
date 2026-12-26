mod stretch;
#[cfg(test)]
mod tests;

use std::borrow::Cow;

use model::Absolute;
use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthStr;

use crate::screen::Screen;
use crate::style::Tone;

/// Words that tell one thing, in the tone of what they tell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words {
    text: Cow<'static, str>,
    tone: Option<Tone>,
    /// Where they lead whoever clicks on them.
    to: Option<Absolute>,
    /// Whether they are said whole where the line they end is cut.
    whole: bool,
}

/// Words after each other, each in its own tone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line(Vec<Words>, Option<Box<Line>>);

impl Tone {
    /// `text` in this tone.
    #[must_use]
    pub fn say(self, text: impl Into<Cow<'static, str>>) -> Words {
        Words { text: text.into(), tone: Some(self), to: None, whole: false }
    }
}

impl Words {
    /// The same words, which lead there in a terminal that can.
    #[must_use]
    pub fn to(self, url: Absolute) -> Self {
        Self { to: Some(url), ..self }
    }

    /// The same words, which stay whole where the line they end is cut.
    #[must_use]
    pub fn whole(self) -> Self {
        Self { whole: true, ..self }
    }

    /// Other words that look the same and lead there too.
    pub(crate) fn saying(&self, text: String) -> Self {
        Self { text: text.into(), ..self.clone() }
    }

    /// The words alone.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The tone they are in, if any.
    #[must_use]
    pub fn tone(&self) -> Option<Tone> {
        self.tone
    }

    /// Where they lead, if anywhere.
    #[must_use]
    pub fn link(&self) -> Option<&Absolute> {
        self.to.as_ref()
    }

    /// They, as this screen shows them.
    fn draw(&self, screen: &Screen) -> String {
        let text = self.tone.map_or_else(|| self.text.to_string(), |tone| screen.tint(tone, &self.text));
        match &self.to {
            Some(url) => screen.link(url, text),
            None => text,
        }
    }
}

impl<T: Into<Cow<'static, str>>> From<T> for Words {
    fn from(text: T) -> Self {
        Self { text: text.into(), tone: None, to: None, whole: false }
    }
}

impl<T: Into<Words>> From<T> for Line {
    fn from(words: T) -> Self {
        Self(vec![words.into()], None)
    }
}

impl Line {
    /// Adds a whole line at the end.
    #[must_use]
    pub fn then(mut self, line: Self) -> Self {
        self.0.extend(line.0);
        self
    }

    /// With these words after it.
    #[must_use]
    pub fn and(mut self, words: impl Into<Words>) -> Self {
        self.0.push(words.into());
        self
    }

    /// It, which says `shorter` where it has not the room to be cut into.
    #[must_use]
    pub fn or(mut self, shorter: Self) -> Self {
        self.1 = Some(Box::new(match self.1.take() {
            Some(first) => first.or(shorter),
            None => shorter,
        }));
        self
    }

    /// Its words.
    pub fn words(&self) -> impl Iterator<Item = &Words> {
        self.0.iter()
    }

    /// How many columns of a terminal it takes.
    #[must_use]
    pub fn width(&self) -> usize {
        self.0.iter().map(|words| words.text.width()).sum()
    }

    /// The columns it takes with the least it can say without a letter left out.
    #[must_use]
    pub fn least(&self) -> usize {
        self.1.as_ref().map_or_else(|| self.width(), |shorter| shorter.least())
    }

    /// It in `most` columns: as it is where it is no wider, or else the first of its shorter forms that is; the last of
    /// them is cut in the middle, with a mark where letters are left out.
    #[must_use]
    pub fn cut(&self, most: usize) -> Self {
        let wide = self.width();
        if wide <= most {
            return self.clone();
        }
        if let Some(shorter) = &self.1 {
            return shorter.cut(most);
        }
        let (cut, whole) = self.0.split_at(self.0.iter().rposition(|words| !words.whole).map_or(0, |last| last + 1));
        let end = Self(whole.to_vec(), None);
        if !whole.is_empty() && end.width() < most {
            return Self(cut.to_vec(), None).cut(most - end.width()).then(end);
        }
        // The end of a name says more than its middle: what it ends in is kept.
        let head = most.saturating_sub(1) / 2;
        let tail = most.saturating_sub(1) - head;
        let (mut at, mut marked) = (0, false);
        let mut words = Vec::new();
        for word in &self.0 {
            let mut text = String::new();
            // What is seen as one sign is kept or left out whole: a joined emoji is one.
            for letter in word.text.graphemes(true) {
                let columns = letter.width();
                if at + columns <= head || at >= wide - tail {
                    text.push_str(letter);
                } else if !marked {
                    text.push('\u{2026}');
                    marked = true;
                }
                at += columns;
            }
            words.push(Words { text: text.into(), ..word.clone() });
        }
        Self(words, None)
    }

    /// It, as this screen shows it.
    #[must_use]
    pub fn draw(&self, screen: &Screen) -> String {
        self.0.iter().map(|words| words.draw(screen)).collect()
    }
}
