use ratatui_core::layout::Rect;
use show::{Tone, glyph, grid};
use unicode_width::UnicodeWidthStr as _;

use super::Tui;
use super::spot::Spot;
use crate::canvas::Frame;

/// The tabs and whose they are, over a line that is thick under the one that is shown.
impl Tui {
    /// The blanks between two tabs, when all of them fit side by side.
    pub(super) fn between(&self) -> Option<u16> {
        let room = usize::from(self.size.0.saturating_sub(2 * Self::EDGE));
        let names: usize = self.tabs.iter().map(|name| name.width()).sum();
        let gaps = self.tabs.len().saturating_sub(1);
        (1..=4).rev().find(|gap| names + gaps * usize::from(*gap) <= room)
    }

    pub(super) fn head(&mut self, to: &mut Frame) {
        let gap = self.between();
        Self::put(to, 0, 1, &glyph::RULE.repeat(self.size.0.into()), Tone::Quiet.style().into());
        match gap {
            Some(gap) => self.every(to, gap),
            None => self.some(to),
        }
    }

    /// All of them side by side.
    fn every(&mut self, to: &mut Frame, gap: u16) {
        let mut x = Self::EDGE;
        for nth in 0..self.tabs.len() {
            x = self.name(to, x, nth) + gap;
        }
    }

    /// One tab from `x` on, which can be clicked on; says where it ends.
    fn name(&mut self, to: &mut Frame, x: u16, nth: usize) -> u16 {
        let name = self.tabs.get(nth).copied().unwrap_or_default();
        let shown = nth == self.tab;
        let tone = if shown { Tone::Ink } else { Tone::Quiet };
        let end = Self::put(to, x, 0, name, tone.style().into());
        // The line under a tab is part of it.
        self.spots.push((Rect::new(x, 0, end.saturating_sub(x), 2), Spot::Tab(nth)));
        if shown {
            Self::put(to, x, 1, &glyph::HERE.repeat(name.width()), Tone::Ink.style().into());
        }
        end
    }

    /// Too many for the screen: the one that is shown with the one before and as many after as fit, and a sign where
    /// there are more, which leads there.
    fn some(&mut self, to: &mut Frame) {
        let first = self.tab.saturating_sub(1);
        let gap = grid::EDGE;
        let mut x = Self::EDGE;
        if first > 0 {
            let end = Self::put(to, x, 0, glyph::BACK, Tone::Strong.style().into());
            self.spots.push((Rect::new(x, 0, gap, 2), Spot::Tab(first - 1)));
            x = end + 1;
        }
        for nth in first..self.tabs.len() {
            let wide = u16::try_from(self.tabs.get(nth).map_or(0, |name| name.width())).unwrap_or(u16::MAX);
            let after = if nth + 1 < self.tabs.len() { gap + 1 } else { 0 };
            if nth > self.tab && x + wide + after + Self::EDGE > self.size.0 {
                self.spots.push((Rect::new(x, 0, gap, 2), Spot::Tab(nth)));
                Self::put(to, x, 0, glyph::PICK, Tone::Strong.style().into());
                return;
            }
            x = self.name(to, x, nth) + gap;
        }
    }
}
