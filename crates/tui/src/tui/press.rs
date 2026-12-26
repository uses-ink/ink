use super::pane::Pane;
use super::{Did, Mode, Tui};
use crate::keys::Key;

/// What keys do.
impl Tui {
    /// Takes a key with the one that comes after it: what is pasted into find is looked for once, when all of it is there.
    pub fn press_before(&mut self, key: Key, next: Option<Key>) -> Did {
        let mut did = self.press(key);
        if let Did::Find(text) = did {
            (self.owed, did) = (Some(text), Did::Nothing);
        }
        if matches!(next, Some(Key::Pasted(_))) {
            return did;
        }
        self.owed.take().map_or(did, Did::Find)
    }

    /// Takes a key.
    pub fn press(&mut self, key: Key) -> Did {
        if key == Key::Redraw {
            self.canvas.forget();
            return Did::Nothing;
        }
        self.said = None;
        // Nothing is seen on a screen too small, so nothing is done there but leaving.
        if self.small() {
            return if matches!(key, Key::Stop | Key::Char('q' | 'Q')) { Did::Leave } else { Did::Nothing };
        }
        if let Some(did) = self.point(key) {
            return did;
        }
        if key == Key::Stop {
            return Did::Leave;
        }
        if let Some(did) = self.mode.press(key).or_else(|| self.legend_key(key)).or_else(|| self.seek_key(key)) {
            return did;
        }
        let last = self.tabs.len().saturating_sub(1);
        let inside = self.focus() == Pane::Side;
        match key {
            Key::Left | Key::Before => return Did::Tab(self.tab.checked_sub(1).unwrap_or(last)),
            Key::Right | Key::Next => return Did::Tab(if self.tab == last { 0 } else { self.tab + 1 }),
            Key::Up | Key::Char('k') => return self.step(1, false),
            Key::Down | Key::Char('j') => return self.step(1, true),
            Key::PageUp => return self.page(false),
            Key::PageDown => return self.page(true),
            Key::Char(' ') => return self.leaf(true),
            Key::Home => return self.end(false),
            Key::End => return self.end(true),
            Key::Escape | Key::Backspace | Key::Char('q' | 'Q') if inside => (self.inside, self.sought) = (false, None),
            Key::Enter if inside => {}
            _ if self.hinted(key) => return Did::Act(key),
            Key::Char('g') => return self.end(false),
            Key::Char('G') => return self.end(true),
            Key::Enter => self.enter(),
            Key::Escape | Key::Backspace => return Did::Up,
            Key::Char('q' | 'Q') => return Did::Leave,
            Key::Char('?') => self.mode = Mode::Legend(0),
            Key::Char(digit) => {
                let tab = digit.to_digit(10).and_then(|digit| usize::try_from(digit).ok()?.checked_sub(1));
                return tab.filter(|tab| *tab <= last).map_or(Did::Nothing, Did::Tab);
            }
            _ => {}
        }
        Did::Nothing
    }

    /// Whether this key is among the hints.
    pub(super) fn hinted(&self, key: Key) -> bool {
        self.view.hints.iter().any(|hint| hint.key == key)
    }

    /// Picks another row, or moves the page where there is none to pick.
    fn step(&mut self, by: usize, down: bool) -> Did {
        self.turn(self.focus(), by, down)
    }

    /// A screen up or down, of what the arrows move in.
    fn page(&mut self, down: bool) -> Did {
        let (_, room) = self.rows(self.focus());
        self.step(room.saturating_sub(1).max(1), down)
    }

    /// To the start of it all, or to its end.
    fn end(&mut self, down: bool) -> Did {
        let focus = self.focus();
        let (rows, room) = self.rows(focus);
        let over = rows.len().saturating_sub(room);
        let to = if down { over } else { 0 };
        if focus == Pane::Side {
            self.deep = Some(to);
            return Did::Nothing;
        }
        let before = self.pick;
        self.pick = if down { self.picks().saturating_sub(1) } else { 0 };
        (self.top, self.follow) = (to, false);
        if self.pick == before { Did::Nothing } else { Did::Picked }
    }

    /// The same, in one of the panes. Past the last row one picks, and above what is scrolled by, the page itself moves.
    pub(super) fn turn(&mut self, focus: Pane, by: usize, down: bool) -> Did {
        let (rows, room) = self.rows(focus);
        let over = rows.len().saturating_sub(room);
        let moved = |at: usize| if down { at.saturating_add(by).min(over) } else { at.saturating_sub(by) };
        if focus == Pane::Side {
            self.deep = Some(moved(self.deep_in(&rows, room)));
            return Did::Nothing;
        }
        // Keys may come faster than the screen is drawn.
        self.bring(&rows, room);
        let last = self.picks().checked_sub(1);
        let above = rows.iter().position(|row| row.pick == Some(self.pick)).is_some_and(|at| at < self.top);
        match last {
            Some(last) if down && self.pick < last => self.pick = self.pick.saturating_add(by).min(last),
            Some(_) if !down && !above && self.pick > 0 => self.pick = self.pick.saturating_sub(by),
            _ => {
                (self.top, self.follow) = (moved(self.top), false);
                return Did::Nothing;
            }
        }
        self.follow = true;
        Did::Picked
    }

    /// Reads on in what is beside the page, if that is seen and longer than its place; else a screen down.
    fn leaf(&mut self, down: bool) -> Did {
        let (rows, room) = self.rows(Pane::Side);
        if rows.len() <= room {
            return self.page(down);
        }
        let over = rows.len() - room;
        let by = room.saturating_sub(1).max(1);
        let at = self.deep_in(&rows, room);
        self.deep = Some(if down { (at + by).min(over) } else { at.saturating_sub(by) });
        Did::Nothing
    }

    pub(super) fn picks(&self) -> usize {
        self.laid.picks(&self.view.page)
    }
}
