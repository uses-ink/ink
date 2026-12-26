use std::sync::Arc;

use ratatui_core::layout::Rect;
use show::{Page, Space, grid};

use super::row::Row;
use super::{Share, Tui};

/// Where on the screen the page is, and what belongs to its picked row.
#[derive(Debug, Clone, Copy)]
pub struct Panes {
    pub page: Option<Rect>,
    pub side: Option<Rect>,
}

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Page,
    Side,
}

impl Tui {
    /// How many lines are above the page.
    pub(super) const HEAD: u16 = 3;
    /// How many lines are seen above where the eye is meant to start.
    const ABOVE: usize = 3;
    /// The narrowest screen on which both are seen at once.
    const WIDE: u16 = grid::SPLIT;

    pub(super) fn panes(&self) -> Panes {
        let (width, height) = self.size;
        let all = Rect::new(0, Self::HEAD, width, height.saturating_sub(Self::HEAD + self.foot()));
        if self.view.side.is_none() {
            return Panes { page: Some(all), side: None };
        }
        if self.inside && (self.share == Share::Whole || width < Self::WIDE) {
            return Panes { page: None, side: Some(all) };
        }
        if width < Self::WIDE {
            return Panes { page: Some(all), side: None };
        }
        // As wide as the page needs, but no less than a third and no more than a half.
        // Whether eyes are open or shut has no part in how wide it is.
        let needs = self.laid.needs(&self.view.page, Space { blink: false, ..self.space(width) });
        let left = u16::try_from(needs).unwrap_or(u16::MAX).clamp(width / 3, width / 2);
        let page = Rect { width: left, ..all };
        Panes { page: Some(page), side: Some(Rect { x: left + 1, width: width - left - 1, ..all }) }
    }

    /// The pane that arrows move in.
    pub(super) fn focus(&self) -> Pane {
        if self.inside && self.view.side.is_some() { Pane::Side } else { Pane::Page }
    }

    /// The rows of one, as they go where it is; none where it is not seen.
    pub(super) fn rows(&self, of: Pane) -> (Arc<[Row]>, usize) {
        let panes = self.panes();
        let (page, place): (Option<&Page>, _) = match of {
            Pane::Page => (Some(&self.view.page), panes.page),
            Pane::Side => (self.view.side.as_ref(), panes.side),
        };
        page.zip(place).map_or_else(Default::default, |(page, place)| {
            // One column stays free, so that letters never touch the edge.
            (self.laid.rows(of, page, self.space(place.width.saturating_sub(1))), place.height.into())
        })
    }

    /// The first line of the side that is seen: where they are, or at first a little above where the eye is meant to start.
    pub(super) fn deep_in(&self, rows: &[Row], room: usize) -> usize {
        let here = || rows.iter().position(|row| row.here).map_or(0, |at| at.saturating_sub(Self::ABOVE));
        self.deep.unwrap_or_else(here).min(rows.len().saturating_sub(room))
    }

    pub(super) fn space(&self, width: u16) -> Space {
        Space { width: width.into(), few: false, blink: self.blink }
    }
}
