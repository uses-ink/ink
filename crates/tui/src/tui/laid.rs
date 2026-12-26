use std::sync::{Arc, Mutex, PoisonError};

use show::{Page, Space};

use super::pane::Pane;
use super::row::Row;

/// What was laid out, kept until what is shown or how wide it goes changes: a long list is set once, not for every key.
#[derive(Debug, Default)]
pub struct Laid {
    /// With the eyes open and shut: to blink is to swap the two, not to lay everything out again.
    page: [Held<(Space, Arc<[Row]>)>; 2],
    side: Held<(Space, Arc<[Row]>)>,
    needs: Held<(Space, usize)>,
    picks: Held<usize>,
}

#[derive(Debug)]
struct Held<T>(Mutex<Option<T>>);

impl<T> Default for Held<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<T: Clone> Held<T> {
    /// What is kept, if it is `good` still, or else what is made now.
    fn get(&self, good: impl Fn(&T) -> bool, make: impl FnOnce() -> T) -> T {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(kept) = held.as_ref().filter(|kept| good(kept)) {
            return kept.clone();
        }
        held.insert(make()).clone()
    }
}

impl Laid {
    /// A page as rows.
    pub fn rows(&self, of: Pane, page: &Page, space: Space) -> Arc<[Row]> {
        // A long list is not set again for eyes it does not have.
        let space = Space { blink: space.blink && page.blinks(), ..space };
        let [open, shut] = &self.page;
        let held = match of {
            Pane::Page if space.blink => shut,
            Pane::Page => open,
            Pane::Side => &self.side,
        };
        held.get(|(kept, _)| *kept == space, || (space, Row::all(page, space).into())).1
    }

    /// How wide the page wants to be.
    pub fn needs(&self, page: &Page, space: Space) -> usize {
        let widest = || page.set(space).iter().map(|line| line.width() + 3).max().unwrap_or(0);
        self.needs.get(|(kept, _)| *kept == space, || (space, widest())).1
    }

    /// How many rows of the page one can pick.
    pub fn picks(&self, page: &Page) -> usize {
        // How wide it is has no part in that.
        let space = Space { width: usize::MAX, few: false, blink: false };
        let count = || page.set(space).iter().filter_map(|line| line.pick).max().map_or(0, |last| last + 1);
        self.picks.get(|_| true, count)
    }

    /// What is beside the page is another now.
    pub fn turned(&mut self) {
        self.side = Held::default();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use show::{Guy, Line, Page, Space};

    use super::{Laid, Pane};

    #[test]
    fn to_blink_lays_nothing_out_a_third_time() {
        let laid = Laid::default();
        let page = Page::default().guy(Guy::Writing, [Line::from("hi"), Line::default(), Line::default()]).line("a");
        let rows = |blink| laid.rows(Pane::Page, &page, Space { width: 80, few: false, blink });
        let (open, shut) = (rows(false), rows(true));
        assert!(Arc::ptr_eq(&open, &rows(false)) && Arc::ptr_eq(&shut, &rows(true)));
    }
}
