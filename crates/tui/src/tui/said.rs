use ratatui_core::style::Style;
use show::{Line, Page, Tone, glyph};
use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthStr as _;

use super::pane::Pane;
use super::row::Row;
use super::{Mode, Tui};
use crate::canvas::Frame;

/// The lines that ask or say something, and what is typed on the last of them.
pub(super) struct Said<'a> {
    rows: Vec<Row>,
    /// What is typed, with where on the last row it begins.
    input: Option<(&'a tui_input::Input, u16)>,
}

impl Said<'_> {
    pub(super) fn tall(&self) -> usize {
        self.rows.len().max(1)
    }
}

impl Tui {
    /// The least room for an answer beside its question.
    const ANSWER: usize = 16;

    pub(super) fn said(&self) -> Said<'_> {
        let width = self.size.0.saturating_sub(1);
        let set = |line: Line| Row::all(&Page::default().line(line), self.space(width));
        let mut rows = self.said.clone().map(|(line, _)| set(line)).unwrap_or_default();
        let (question, input): (Line, _) = match &self.mode {
            Mode::Ask(question, input) => (question.clone(), input),
            Mode::Find(input) => (Tone::Ink.say("find").into(), input),
            Mode::Seek(input) => (self.seeking(), input),
            Mode::Sure(line) => {
                rows.extend(set(line.clone()));
                return Said { rows, input: None };
            }
            Mode::Look | Mode::Legend(_) => return Said { rows, input: None },
        };
        let mark = usize::from(Self::EDGE) + question.width() + 3;
        let question = set(question);
        let short = question.len() == 1;
        rows.extend(question);
        // A long question has the answer under it.
        let at = if short && mark + Self::ANSWER <= usize::from(width) {
            u16::try_from(mark - 3).unwrap_or_default()
        } else {
            rows.push(Row::default());
            Self::EDGE
        };
        Said { rows, input: Some((input, at)) }
    }

    /// Writes it from `y` down to where the keys are.
    pub(super) fn message(&self, to: &mut Frame, y: u16, keys: u16) {
        let Said { rows, input } = self.said();
        let mut at = y;
        // Where it is too long for its place, its end is what counts: there is what one types, and what to do.
        for row in rows.iter().skip(rows.len().saturating_sub(keys.saturating_sub(y).into())) {
            Self::spans(to, 0, at, &row.spans);
            at += 1;
        }
        let y = at.saturating_sub(1).max(y);
        if matches!(self.mode, Mode::Sure(_)) {
            to.cursor = Some((Self::EDGE, y));
        }
        let Some((input, x)) = input else { return };
        let mark = if x == Self::EDGE { "" } else { " " };
        let x = Self::put(to, x, y, &format!("{mark}{} ", glyph::PICK), Tone::Ink.style().into());
        let room = usize::from(self.size.0.saturating_sub(x + 1));
        let scroll = input.visual_scroll(room);
        let mut before = 0;
        let typed = input.value().graphemes(true).skip_while(|letter| {
            before += letter.width();
            before <= scroll
        });
        let typed: String = typed.collect();
        Self::put(to, x, y, &typed, Style::new());
        let at = u16::try_from(input.visual_cursor().saturating_sub(scroll)).unwrap_or_default();
        to.cursor = Some(((x + at).min(self.size.0.saturating_sub(1)), y));
    }

    /// Spans of the line that asks what is searched for, with how often it is there.
    fn seeking(&self) -> Line {
        let line = Line::from(Tone::Ink.say("search"));
        match self.found() {
            Some((_, 0)) => {
                let part = self.view.side.as_ref().filter(|_| self.focus() == Pane::Side).and_then(Page::partial);
                let not = part.map_or_else(|| "not in it".to_owned(), |part| format!("not in {part}"));
                line.and("  ").and(Tone::Odd.say(not))
            }
            Some((nth, all)) => line.and("  ").and(Tone::Quiet.say(format!("{nth} of {all}"))),
            None => line,
        }
    }
}
