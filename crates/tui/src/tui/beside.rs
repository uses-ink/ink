use show::Page;
use tui_input::Input;

use super::{Hint, Mode, Tui};

/// What belongs to the picked row, and whether they are in it.
impl Tui {
    /// Shows what there is to see of the picked row, and what can be done now that it is picked.
    pub fn beside(&mut self, side: Option<Page>, hints: Vec<Hint>) {
        (self.view.side, self.view.hints) = (side, hints);
        (self.deep, self.sought) = (None, None);
        self.laid.turned();
    }

    /// Whether they are asked nothing and read nothing, so that what is shown may change.
    #[must_use]
    pub fn rests(&self) -> bool {
        !self.inside && self.sought.is_none() && matches!(self.mode, Mode::Look)
    }

    /// Goes into that.
    pub fn enter(&mut self) {
        self.inside = self.view.side.is_some();
    }

    /// Comes out of it again.
    pub fn back(&mut self) {
        (self.inside, self.sought) = (false, None);
    }

    /// Whether they are in what belongs to the picked row, whatever they are asked there.
    #[must_use]
    pub fn reads(&self) -> bool {
        self.inside && !matches!(self.mode, Mode::Legend(_))
    }

    /// Ends what is asked or searched for, without a word of it.
    pub fn settle(&mut self) {
        (self.mode, self.sought) = (Mode::Look, None);
    }

    /// Asks what to look for, and tells each time it changes.
    pub fn find(&mut self) {
        self.inside = false;
        self.mode = Mode::Find(Input::default());
    }
}
