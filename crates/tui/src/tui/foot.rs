use ratatui_core::layout::Rect;
use show::{Tone, grid};
use unicode_width::UnicodeWidthStr as _;

use super::pane::Pane;
use super::spot::Spot;
use super::{Hint, Mode, Tui};
use crate::canvas::Frame;
use crate::keys::Key;

impl Hint {
    fn wide(self) -> u16 {
        u16::try_from(self.shown.width() + 1 + self.does.width()).unwrap_or(u16::MAX)
    }

    const fn new(key: Key, shown: &'static str, does: &'static str) -> Self {
        Self { key, shown, does }
    }
}

/// What is under the page: a line or more that asks or says something, then one line of keys. On its left are those that do
/// something here, as many as fit, what enter does first; on its right how far down one is, and the ways to the rest and
/// out.
impl Tui {
    /// How many lines are under the page.
    pub(super) fn foot(&self) -> u16 {
        let said = self.said().tall().min(usize::from(self.size.1 / 3).max(1));
        u16::try_from(said + 1).unwrap_or(u16::MAX)
    }

    pub(super) fn under(&mut self, to: &mut Frame) {
        let keys = self.size.1.saturating_sub(1);
        self.message(to, self.size.1.saturating_sub(self.foot()), keys);
        self.keys(to, keys);
    }

    /// The keys that do something now, but for those at the right end. `read` when what is beside the page goes on.
    fn keys_now(&self, read: bool) -> Vec<Hint> {
        let hint = Hint::new;
        match self.mode {
            Mode::Ask(..) => vec![hint(Key::Enter, "enter", "done"), hint(Key::Escape, "esc", "never mind")],
            Mode::Find(_) => vec![hint(Key::Enter, "enter", "keep"), hint(Key::Escape, "esc", "clear")],
            Mode::Seek(_) => vec![hint(Key::Enter, "enter", "keep"), hint(Key::Escape, "esc", "never mind")],
            Mode::Sure(_) => vec![hint(Key::Char('y'), "y", "yes"), hint(Key::Char('n'), "n", "no")],
            Mode::Legend(_) => vec![hint(Key::Escape, "esc", "back")],
            Mode::Look if self.sought.is_some() => vec![
                hint(Key::Char('n'), "n", "next"),
                hint(Key::Char('N'), "N", "before"),
                hint(Key::Escape, "esc", "done"),
            ],
            Mode::Look => {
                let inside = self.focus() == Pane::Side;
                let open = !inside && self.view.side.is_some() && !self.hinted(Key::Enter);
                let within = inside.then_some([
                    hint(Key::PageDown, "\u{2191} \u{2193}", "scroll"),
                    hint(Key::Char('/'), "/", "search"),
                ]);
                // Where `q` is not told, another way back is.
                let back = (inside && self.narrow()).then_some(hint(Key::Escape, "esc", "back"));
                let own = self.view.hints.iter().copied();
                let own = own.filter(|hint| !inside || !matches!(hint.key, Key::Enter | Key::Escape | Key::Char('/')));
                // What is beside the list goes on: nothing else would say so.
                let read = read.then_some(hint(Key::Char(' '), "space", "read on"));
                let open = open.then_some(hint(Key::Enter, "enter", "open"));
                open.into_iter().chain(back).chain(within.into_iter().flatten()).chain(own).chain(read).collect()
            }
        }
    }

    fn narrow(&self) -> bool {
        self.size.0 < grid::NARROW
    }

    /// What stands at the right end: every key, and the way out where there is room for it.
    fn away(&self) -> Vec<Hint> {
        if !matches!(self.mode, Mode::Look) {
            return Vec::new();
        }
        // As in what else shows a text, `q` ends that first.
        let does = if self.focus() == Pane::Side { "back" } else { "leave" };
        let out = (!self.narrow()).then_some(Hint::new(Key::Char('q'), "q", does));
        std::iter::once(Hint::new(Key::Char('?'), "?", "keys")).chain(out).collect()
    }

    fn keys(&mut self, to: &mut Frame, y: u16) {
        let read = {
            let (beside, room) = self.rows(Pane::Side);
            self.focus() == Pane::Page && beside.len() > room
        };
        let mut right = self.size.0.saturating_sub(Self::EDGE);
        for hint in self.away().into_iter().rev() {
            right = right.saturating_sub(hint.wide());
            self.hint(to, right, y, hint);
            right = right.saturating_sub(grid::APART);
        }
        right = self.counter(to, right, y);
        let mut x = Self::EDGE;
        for hint in self.keys_now(read) {
            // What does not fit is told by `?`.
            if x.saturating_add(hint.wide()) > right {
                break;
            }
            x = self.hint(to, x, y, hint) + grid::APART;
        }
    }

    /// How much of a long page is seen, left of what ends at `right`; says where what is left of it may end.
    fn counter(&self, to: &mut Frame, right: u16, y: u16) -> u16 {
        // What `?` shows says the same of itself: that there is more.
        let (all, room, top) = if let Mode::Legend(from) = self.mode {
            let (rows, room) = self.keys_rows();
            (rows.len(), room, from)
        } else {
            let (rows, room) = self.rows(self.focus());
            let top = if self.focus() == Pane::Side { self.deep.unwrap_or_default() } else { self.top };
            (rows.len(), room, top)
        };
        let seen = format!("{} of {all}", (top + room).min(all));
        let wide = u16::try_from(seen.width()).unwrap_or(u16::MAX);
        let Some(x) = right.checked_sub(wide).filter(|x| all > room && *x > Self::EDGE) else { return right };
        // Where no hints are told at the right, nothing stands between it and the edge.
        Self::put(to, x, y, &seen, Tone::Quiet.style().into());
        x.saturating_sub(grid::APART)
    }

    /// Writes a hint there, which can be clicked on, and says where it ends.
    fn hint(&mut self, to: &mut Frame, x: u16, y: u16, hint: Hint) -> u16 {
        self.spots.push((Rect::new(x, y, hint.wide(), 1), Spot::Key(hint.key)));
        let x = Self::put(to, x, y, hint.shown, Tone::Strong.style().into());
        Self::put(to, x + 1, y, hint.does, Tone::Quiet.style().into())
    }
}
