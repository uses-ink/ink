use ratatui_core::layout::Position;

use super::mode::Mode;
use super::pane::Pane;
use super::{Did, Tui};
use crate::keys::Key;

/// What can be clicked on.
#[derive(Debug, Clone, Copy)]
pub enum Spot {
    Tab(usize),
    Row(usize),
    /// What belongs to the picked row.
    Side,
    /// A hint, which does what its key does.
    Key(Key),
}

impl Tui {
    /// How many lines the wheel turns at once.
    const NOTCH: usize = 3;

    /// Does what the mouse is for; none when it was a key.
    pub(super) fn point(&mut self, key: Key) -> Option<Did> {
        let (x, y, wheel) = match key {
            Key::Click(x, y) => (x, y, None),
            Key::WheelUp(x, y) => (x, y, Some(false)),
            Key::WheelDown(x, y) => (x, y, Some(true)),
            _ => return None,
        };
        if matches!(self.mode, Mode::Legend(_)) {
            if let Some(down) = wheel {
                return Some(self.legend_wheel(down));
            }
            // A click puts the keys away again.
            self.mode = Mode::Look;
            return Some(Did::Nothing);
        }
        let spot = self.spots.iter().find(|(place, _)| place.contains(Position { x, y })).map(|(_, spot)| *spot);
        // A question is about the row that was picked when it was asked.
        let free = matches!(self.mode, Mode::Look | Mode::Find(_));
        if let Some(down) = wheel {
            return Some(if free { self.wheel(spot, down) } else { Did::Nothing });
        }
        Some(match spot {
            Some(Spot::Key(key)) => self.press(key),
            // A question is answered first.
            _ if !free => Did::Nothing,
            Some(Spot::Tab(tab)) => Did::Tab(tab),
            Some(Spot::Row(row)) => {
                self.mode = Mode::Look;
                self.inside = false;
                // A second click goes in, as enter does.
                if self.pick == row {
                    self.press(Key::Enter)
                } else {
                    self.choose(row);
                    Did::Picked
                }
            }
            Some(Spot::Side) => {
                self.mode = Mode::Look;
                self.enter();
                Did::Nothing
            }
            None => Did::Nothing,
        })
    }

    /// Turns the pane that the wheel is over. A list moves with what is picked.
    fn wheel(&mut self, spot: Option<Spot>, down: bool) -> Did {
        let side = matches!(spot, Some(Spot::Side)) || self.focus() == Pane::Side && self.panes().page.is_none();
        if side {
            return self.turn(Pane::Side, Self::NOTCH, down);
        }
        // Arrows move what was turned last.
        self.inside = false;
        let by = if self.picks() == 0 { Self::NOTCH } else { 1 };
        self.turn(Pane::Page, by, down)
    }
}
