use show::{Columns, Line, Page, Tone};

use super::row::Row;
use super::{Did, Mode, Tui};
use crate::canvas::Frame;
use crate::keys::Key;

/// What `?` shows: every key, those of the page one is on first.
impl Tui {
    /// The keys that do the same everywhere, by what they are for.
    const EVERYWHERE: [(&'static str, &'static [(&'static str, &'static str)]); 3] = [
        (
            "to move",
            &[
                ("\u{2191} \u{2193}  j k", "a row"),
                ("pgup  pgdn", "a screen"),
                ("home end  g G", "start, end"),
                ("\u{2190} \u{2192}  tab", "tabs, or a number"),
            ],
        ),
        (
            "in and out",
            &[
                ("enter", "open"),
                ("click, twice", "pick, open"),
                ("esc  backspace", "back"),
                ("ctrl-l", "draw again"),
                ("q Q  ctrl-c", "leave"),
            ],
        ),
        ("to read", &[("space", "read on"), ("/  then n N", "search a text"), ("shift and drag", "mark text")]),
    ];

    fn keys_page(&self) -> Page {
        let row = |(key, does): (&'static str, &'static str)| {
            [Line::from(Tone::Strong.say(key)), Tone::Quiet.say(does).into()]
        };
        let here = self.view.hints.iter().map(|hint| (hint.shown, hint.does));
        let head = |about: &'static str| Line::from(Tone::Ink.say("keys")).and("  ").and(Tone::Quiet.say(about));
        let here: Vec<_> = here.map(row).collect();
        let page = Page::default();
        let page = if here.is_empty() { page } else { page.line(head("on this page")).under(Columns(here)) };
        Self::EVERYWHERE.into_iter().fold(page, |page, (about, keys)| {
            page.line(head(about)).under(Columns(keys.iter().copied().map(row).collect()))
        })
    }

    pub(super) fn keys_rows(&self) -> (Vec<Row>, usize) {
        let room = usize::from(self.size.1.saturating_sub(Self::HEAD + self.foot()));
        (Row::all(&self.keys_page(), self.space(self.size.0.saturating_sub(1))), room)
    }

    pub(super) fn legend(&mut self, to: &mut Frame, from: usize) {
        to.cursor = Some((Self::EDGE, Self::HEAD));
        let (rows, room) = self.keys_rows();
        for (row, y) in rows.iter().skip(from).take(room).zip(Self::HEAD..) {
            Self::spans(to, 0, y, &row.spans);
        }
    }

    /// Moves it by so many lines.
    fn legend_move(&mut self, by: usize, down: bool) -> Did {
        let (rows, room) = self.keys_rows();
        if let Mode::Legend(from) = &mut self.mode {
            let over = rows.len().saturating_sub(room);
            *from = if down { (*from + by).min(over) } else { from.saturating_sub(by) };
        }
        Did::Nothing
    }

    pub(super) fn legend_wheel(&mut self, down: bool) -> Did {
        self.legend_move(1, down)
    }

    /// Takes a key while they are read; none when they are not.
    pub(super) fn legend_key(&mut self, key: Key) -> Option<Did> {
        if !matches!(self.mode, Mode::Legend(_)) {
            return None;
        }
        let screen = self.keys_rows().1.saturating_sub(1).max(1);
        Some(match key {
            Key::Up | Key::Char('k') => self.legend_move(1, false),
            Key::Down | Key::Char('j') => self.legend_move(1, true),
            Key::PageUp => self.legend_move(screen, false),
            Key::PageDown | Key::Char(' ') => self.legend_move(screen, true),
            _ => {
                self.mode = Mode::Look;
                Did::Nothing
            }
        })
    }
}
