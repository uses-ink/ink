use ratatui_core::layout::Rect;
use ratatui_core::style::{Modifier, Style};
use show::{Tone, glyph, grid};

use super::pane::Pane;
use super::row::{Look, Row, Span};
use super::spot::Spot;
use super::{Mode, Tui};
use crate::canvas::{Frame, Link};

/// How a frame is laid out: the tabs, the page with what belongs to its picked row, lines that say or ask something, and
/// the keys.
impl Tui {
    /// How far in the tabs and the keys are.
    pub(super) const EDGE: u16 = grid::EDGE;

    /// Whether nothing of a visit fits on the screen.
    pub(super) fn small(&self) -> bool {
        self.size.0 < Self::LEAST.0 || self.size.1 < Self::LEAST.1
    }

    /// What makes the screen show how it is now.
    pub fn draw(&mut self) -> String {
        let mut to = Frame::new(self.size);
        self.spots.clear();
        if self.small() {
            // It may have been made small in the middle of a visit.
            Self::put(&mut to, 0, 0, "too small", Tone::Strong.style().into());
            Self::put(&mut to, 0, 1, "q leaves", Tone::Quiet.style().into());
            return self.canvas.paint(to);
        }
        self.head(&mut to);
        if let Mode::Legend(from) = self.mode {
            self.legend(&mut to, from);
        } else {
            self.body(&mut to);
        }
        self.under(&mut to);
        self.canvas.paint(to)
    }

    fn body(&mut self, to: &mut Frame) {
        let panes = self.panes();
        if let Some(place) = panes.page {
            let (rows, room) = self.rows(Pane::Page);
            self.bring(&rows, room);
            self.top = self.top.min(rows.len().saturating_sub(room));
            self.pane(to, place, &rows, self.top);
            if self.focus() == Pane::Page {
                // What reads or enlarges the screen for someone follows the cursor.
                to.cursor = to.cursor.or(Some((place.x + Self::EDGE, place.y)));
                self.lit(to, place, &rows, self.top);
            }
        }
        if let Some(place) = panes.side {
            let (rows, room) = self.rows(Pane::Side);
            let deep = self.deep_in(&rows, room);
            self.deep = Some(deep);
            self.pane(to, place, &rows, deep);
            if self.focus() == Pane::Side {
                to.cursor = Some((place.x + Self::EDGE, place.y));
                self.lit(to, place, &rows, deep);
            }
            self.spots.push((place, Spot::Side));
            if let Some(x) = place.x.checked_sub(1) {
                let tone = if self.inside { Tone::Ink } else { Tone::Quiet };
                // It hangs from the line under the tabs, thick or thin.
                let under = place.y.saturating_sub(2);
                let thick = to.letters.cell((x, under)).is_some_and(|cell| cell.symbol() == glyph::HERE);
                let (knot, over) = if thick { (glyph::MEET_HERE, Tone::Ink) } else { (glyph::MEET, Tone::Quiet) };
                Self::put(to, x, under, knot, over.style().into());
                for y in place.y.saturating_sub(1)..place.bottom() {
                    Self::put(to, x, y, glyph::SIDE, tone.style().into());
                }
            }
        }
    }

    /// Brings the picked row into sight, when it was picked since this was done last.
    pub(super) fn bring(&mut self, rows: &[Row], room: usize) {
        let picked = |row: &Row| row.pick == Some(self.pick);
        if std::mem::take(&mut self.follow)
            && let (Some(first), Some(last)) = (rows.iter().position(picked), rows.iter().rposition(picked))
        {
            // The head of a page is seen again with its first row, even where the end of that row is not; one taller than
            // the screen is seen from where it begins.
            let (first, last) = if self.pick == 0 && first < room { (0, 0) } else { (first, last) };
            self.top = self.top.max((last + 1).saturating_sub(room)).min(first);
        }
    }

    pub(super) fn pane(&mut self, to: &mut Frame, place: Rect, rows: &[Row], top: usize) {
        for (row, y) in rows.iter().skip(top).zip(place.y..place.bottom()) {
            if let Some(pick) = row.pick {
                self.spots.push((Rect { y, height: 1, ..place }, Spot::Row(pick)));
            }
            let picked = row.pick.is_some() && row.pick == Some(self.pick);
            let Some(first) = row.spans.first().filter(|_| picked) else {
                Self::spans(to, place.x, y, &row.spans);
                continue;
            };
            let edge = u16::try_from(first.x.saturating_sub(2)).unwrap_or_default();
            if row.first {
                Self::put(to, place.x + edge, y, glyph::PICK, Tone::Ink.style().into());
                to.cursor = Some((place.x + edge, y));
            }
            let loud = |style: Style| style.remove_modifier(Modifier::DIM).add_modifier(Modifier::BOLD);
            let mut spans = row.spans.clone();
            for span in &mut spans {
                span.look.style = loud(span.look.style);
            }
            Self::spans(to, place.x, y, &spans);
        }
    }

    /// Writes spans from there on, with their links, and says where they end.
    pub(super) fn spans(to: &mut Frame, from: u16, y: u16, spans: &[Span]) -> u16 {
        spans.iter().fold(from, |_, Span { x, text, look: Look { style, link }, .. }| {
            let x = from.saturating_add(u16::try_from(*x).unwrap_or(u16::MAX));
            let end = Self::put(to, x, y, text, *style);
            to.links.extend(link.clone().map(|to| Link { x, y, wide: end.saturating_sub(x), to }));
            end
        })
    }

    /// Writes a text there in place of what was, cut where the screen ends, and says where it ends.
    pub(super) fn put(to: &mut Frame, x: u16, y: u16, text: &str, style: Style) -> u16 {
        let size = to.letters.area;
        if x >= size.width || y >= size.height {
            return x;
        }
        to.letters.set_stringn(x, y, text, usize::from(size.width - x), Style::reset().patch(style)).0
    }
}
