use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::Modifier;
use tui_input::Input;

use super::mark::Mark;
use super::pane::Pane;
use super::row::Row;
use super::{Did, Mode, Tui};
use crate::canvas::Frame;
use crate::keys::Key;

/// What is searched for in the text that is read, and where in it one looks.
#[derive(Debug)]
pub struct Sought {
    text: Vec<char>,
    /// The line of the page it was found on last.
    at: usize,
    /// Which of the places that have it that is, from one, and how many there are.
    found: (usize, usize),
}

/// `/` in a text: it moves to where the letters are as they are typed, and `n` to where they are next.
impl Tui {
    /// How many lines are seen above what was found.
    const BEFORE: usize = 2;

    /// Takes a key that is about searching; none when it is not.
    pub(super) fn seek_key(&mut self, key: Key) -> Option<Did> {
        if let Mode::Seek(input) = &mut self.mode {
            match key {
                Key::Enter => self.mode = Mode::Look,
                Key::Escape => (self.mode, self.sought) = (Mode::Look, None),
                // Any other key is taken and dropped: a tab changed by mistake would lose the search.
                key => {
                    if let Some(change) = Mode::change(key, input) {
                        input.handle(change);
                        let text = Mark::lower(input.value());
                        let from = self.seen_from();
                        self.sought = (!text.is_empty()).then_some(Sought { text, at: from, found: (0, 0) });
                        self.jump(from, true);
                    }
                }
            }
            return Some(Did::Nothing);
        }
        let inside = self.focus() == Pane::Side;
        match key {
            Key::Char('/') if inside || (!self.hinted(key) && self.long()) => {
                (self.mode, self.sought) = (Mode::Seek(Input::default()), None);
            }
            Key::Char(step @ ('n' | 'N')) if self.sought.is_some() => self.next(step == 'n'),
            Key::Escape if self.sought.is_some() => self.sought = None,
            _ => return None,
        }
        Some(Did::Nothing)
    }

    /// Whether what the arrows move in is longer than its place.
    fn long(&self) -> bool {
        let (rows, room) = self.rows(self.focus());
        rows.len() > room
    }

    /// The line of the page that is at the top.
    pub(super) fn seen_from(&self) -> usize {
        let top = if self.focus() == Pane::Side { self.deep.unwrap_or_default() } else { self.top };
        self.rows(self.focus()).0.get(top).map_or(0, |row| row.line)
    }

    /// Goes to the place after or before the one looked at; round the end.
    fn next(&mut self, on: bool) {
        let Some((at, (nth, all))) = self.sought.as_ref().map(|sought| (sought.at, sought.found)) else { return };
        if all == 0 {
            return;
        }
        let (rows, _) = self.rows(self.focus());
        let places = self.places(&rows);
        // Counted from none here, and from one where it is said.
        let nth = if on { nth % all } else { (nth + all - 2) % all };
        self.go_to(places.get(nth).map_or(at, |mark| rows.get(mark.row).map_or(at, |row| row.line)), nth);
    }

    /// Goes to the first place from that line on, or else the first of all.
    fn jump(&mut self, from: usize, on: bool) {
        let (rows, _) = self.rows(self.focus());
        let places = self.places(&rows);
        let line = |mark: &Mark| rows.get(mark.row).map_or(0, |row| row.line);
        let nth = places.iter().position(|mark| !on || line(mark) >= from).unwrap_or(0);
        let Some(found) = places.get(nth) else {
            if let Some(sought) = &mut self.sought {
                sought.found = (0, 0);
            }
            return;
        };
        self.go_to(line(found), nth);
    }

    /// Where each place that has it begins.
    fn places(&self, rows: &[Row]) -> Vec<Mark> {
        let marks = self.sought.as_ref().map(|sought| Mark::all(rows, &sought.text)).unwrap_or_default();
        marks.into_iter().filter(|mark| mark.starts).collect()
    }

    /// Brings the place that is `nth` from none, on that line, into sight.
    fn go_to(&mut self, line: usize, nth: usize) {
        let (rows, room) = self.rows(self.focus());
        let places = self.places(&rows);
        let Some(mark) = places.get(nth) else { return };
        let top = mark.row.saturating_sub(Self::BEFORE).min(rows.len().saturating_sub(room));
        if let Some(sought) = &mut self.sought {
            (sought.at, sought.found) = (line, (nth + 1, places.len()));
        }
        if self.focus() == Pane::Side {
            self.deep = Some(top);
        } else {
            (self.top, self.follow) = (top, false);
        }
    }

    /// Finds the same place again, where the rows are others.
    pub(super) fn refind(&mut self) {
        if let Some((line, (nth, _))) = self.sought.as_ref().map(|sought| (sought.at, sought.found)) {
            self.go_to(line, nth.saturating_sub(1));
        }
    }

    /// Counts the places anew in what is another text now, and moves nowhere.
    pub(super) fn recount(&mut self) {
        let (rows, _) = self.rows(self.focus());
        let places = self.places(&rows);
        let Some(sought) = &mut self.sought else { return };
        let lines = places.iter().map(|mark| rows.get(mark.row).map_or(0, |row| row.line));
        let next = lines.clone().enumerate().find(|(_, line)| *line >= sought.at);
        (sought.found, sought.at) = match next.or_else(|| lines.enumerate().next()) {
            Some((nth, line)) => ((nth + 1, places.len()), line),
            None => ((0, 0), sought.at),
        };
    }

    /// Which of the places that have it is looked at, and how many there are.
    pub(super) fn found(&self) -> Option<(usize, usize)> {
        self.sought.as_ref().map(|sought| sought.found)
    }

    /// Turns what is searched for around, where it is seen: told without colour too.
    pub(super) fn lit(&self, to: &mut Frame, place: Rect, rows: &[Row], top: usize) {
        let Some(sought) = &self.sought else { return };
        // Whole lines of the page, so that what goes over the end of a row is found.
        let line = |at: usize| rows.get(at).map(|row| row.line);
        let start = (0..=top).rev().find(|at| *at == 0 || line(*at - 1) != line(*at)).unwrap_or(0);
        let below = top.saturating_add(place.height.into());
        let end = (below..rows.len()).find(|at| line(*at) != line(at.saturating_sub(1))).unwrap_or(rows.len());
        for mark in Mark::all(rows.get(start..end.max(start)).unwrap_or_default(), &sought.text) {
            let Some(y) = (start + mark.row).checked_sub(top).and_then(|at| u16::try_from(at).ok()) else { continue };
            if y >= place.height {
                continue;
            }
            for x in mark.x..mark.x + mark.wide {
                let x = place.x.saturating_add(u16::try_from(x).unwrap_or(u16::MAX));
                let cell = to.letters.cell_mut(Position { x, y: place.y + y }).filter(|_| x < place.right());
                if let Some(cell) = cell {
                    cell.modifier.insert(Modifier::REVERSED);
                    cell.modifier.remove(Modifier::DIM);
                }
            }
        }
    }
}
