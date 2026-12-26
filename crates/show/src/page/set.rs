use unicode_width::UnicodeWidthStr as _;

use crate::screen::Screen;
use crate::words::{Line, Words};
use crate::wrap::Stretch;

/// What a page is set in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    /// How many letters go on a line.
    pub width: usize,
    /// Whether there are few letters beyond those of a keyboard.
    pub few: bool,
    /// Whether the little guy has his eyes shut just now.
    pub blink: bool,
}

/// One line of a page that is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Set {
    /// What is on it, from left to right.
    pub parts: Vec<Part>,
    /// Which of the rows one can do something with it is part of.
    pub pick: Option<usize>,
    /// Whether this is where the eye is meant to start.
    pub here: bool,
}

/// Something on a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// How far in it is.
    pub edge: usize,
    /// What it says.
    pub text: Text,
}

/// What a part says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Text {
    /// Words.
    Line(Line),
    /// Drawn already, colours and all.
    Drawn(String),
}

impl Text {
    /// How many columns of a terminal it takes.
    #[must_use]
    pub fn width(&self) -> usize {
        match self {
            Self::Line(line) => line.width(),
            Self::Drawn(text) => anstream::adapter::strip_str(text).to_string().width(),
        }
    }
}

impl Part {
    /// The parts of a row: one for all that follows each other without a gap.
    fn joined(row: Vec<Stretch<Words>>) -> Vec<Self> {
        let mut parts: Vec<(usize, Line)> = Vec::new();
        let mut end = None;
        let many = row.len();
        for (nth, Stretch { x, text, look, .. }) in row.into_iter().enumerate() {
            let text = if nth + 1 == many { text.trim_end().to_owned() } else { text };
            let next = Some(x + text.width());
            let words = look.saying(text);
            match parts.last_mut().filter(|_| end == Some(x)) {
                Some((_, line)) => line.push(words),
                None => parts.push((x, words.into())),
            }
            end = next;
        }
        parts.into_iter().map(|(edge, line)| Self { edge, text: Text::Line(line) }).collect()
    }
}

impl Set {
    pub(super) fn is_blank(&self) -> bool {
        self.width() == 0
    }

    /// Where it ends.
    #[must_use]
    pub fn width(&self) -> usize {
        let ends = self.parts.iter().map(|part| (part.edge, part.text.width()));
        ends.filter(|(_, wide)| *wide > 0).map(|(edge, wide)| edge + wide).max().unwrap_or(0)
    }

    /// It as lines of no more than `width`, broken between words. What is typed or copied stays in one piece: a terminal
    /// breaks that by itself, and still copies it whole. What is drawn already is as wide as was asked for.
    pub(super) fn wrap(self, width: usize) -> Vec<Self> {
        let words = |part: &Part| matches!(part.text, Text::Line(_));
        if self.width() <= width || !self.parts.iter().all(words) {
            return vec![self];
        }
        let mut rows = Vec::new();
        for Part { edge, text } in &self.parts {
            if let Text::Line(line) = text {
                Stretch::wrap(&line.stretches(), *edge, width, &mut rows);
            }
        }
        rows.into_iter().map(|row| Self { parts: Part::joined(row), ..self }).collect()
    }

    pub(super) fn draw(&self, screen: &Screen) -> String {
        if self.is_blank() {
            return "\n".to_owned();
        }
        let mut out = String::new();
        let mut at = 0;
        for Part { edge, text } in self.parts.iter().filter(|part| part.text.width() > 0) {
            out += &" ".repeat(edge.saturating_sub(at));
            out += &match text {
                Text::Line(line) => line.draw(screen),
                Text::Drawn(text) => text.clone(),
            };
            at = edge + text.width();
        }
        out + "\n"
    }
}
