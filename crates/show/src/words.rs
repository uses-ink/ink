mod stretch;
#[cfg(test)]
mod tests;

use std::borrow::Cow;

use model::Absolute;
use unicode_width::UnicodeWidthStr;

use crate::glyph;
use crate::screen::Screen;
use crate::style::Tone;

mod cut;

/// A sign of ink's own, which has a form for a screen with few letters. A writer's words are none, whatever they hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Own {
    /// One of `glyph`.
    Sign,
    /// Where letters of a line were left out.
    Cut,
}

/// Words that tell one thing, in the tone of what they tell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words {
    text: Cow<'static, str>,
    /// Which of ink's own signs they are, if one.
    own: Option<Own>,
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
        Words { text: text.into(), own: None, tone: Some(self), to: None, whole: false }
    }

    /// One of ink's own signs in this tone, in the letters the screen it goes to has.
    #[must_use]
    pub fn sign(self, sign: &'static str) -> Words {
        Words { own: Some(Own::Sign), ..self.say(sign) }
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
        let said = match self.own.filter(|_| screen.few()) {
            Some(Own::Sign) => glyph::plain(&self.text),
            Some(Own::Cut) => "~",
            None => &self.text,
        };
        let text = self.tone.map_or_else(|| said.to_owned(), |tone| screen.tint(tone, said));
        match &self.to {
            Some(url) => screen.link(url, text),
            None => text,
        }
    }
}

impl<T: Into<Cow<'static, str>>> From<T> for Words {
    fn from(text: T) -> Self {
        Self { text: text.into(), own: None, tone: None, to: None, whole: false }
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

    /// It, as this screen shows it.
    #[must_use]
    pub fn draw(&self, screen: &Screen) -> String {
        self.0.iter().map(|words| words.draw(screen)).collect()
    }
}
