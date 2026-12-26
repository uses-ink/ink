use show::Page;
use tui_input::Input;

use super::pane::Pane;
use super::seek::Sought;
use super::{Hint, Mode, Share, Tui};

/// Where one is in what is read, and what is searched for there.
#[derive(Debug)]
pub struct Reading {
    /// The line of the page that is at the top.
    line: usize,
    sought: Option<Sought>,
}

/// What belongs to the picked row, and whether they are in it.
impl Tui {
    /// Shows what there is to see of the picked row, and what can be done now that it is picked.
    pub fn beside(&mut self, side: Option<Page>, hints: Vec<Hint>) {
        (self.view.side, self.view.hints) = (side, hints);
        (self.deep, self.sought, self.share) = (None, None, Share::Half);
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

    /// Gives what they are in the whole width, until another is shown: lines to copy are not to share it.
    pub fn alone(&mut self) {
        self.share = Share::Whole;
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

    /// Takes where one is, to go there again once what is read was made anew.
    pub fn reading(&mut self) -> Reading {
        Reading { line: self.seen_from(), sought: self.sought.take() }
    }

    /// Goes back there, or as near as what is there now allows.
    pub fn resume(&mut self, Reading { line, sought }: Reading) {
        let (rows, _) = self.rows(Pane::Side);
        // Past the end is the end: what is drawn keeps it in the text.
        self.deep = Some(rows.iter().position(|row| row.line >= line).unwrap_or(rows.len()));
        self.sought = sought;
        self.recount();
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
