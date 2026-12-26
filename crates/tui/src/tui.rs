mod draw;
mod foot;
mod head;
mod laid;
mod legend;
mod mark;
mod mode;
mod pane;
mod press;
mod row;
mod said;
mod seek;
mod spot;

use show::{Line, Page};
use termina::escape::osc::{Osc, Selection};
use tui_input::Input;

use crate::canvas::Canvas;
use crate::keys::Key;
use laid::Laid;
pub(crate) use mode::Mode;
use ratatui_core::layout::Rect;
use seek::Sought;
use spot::Spot;

/// A few pages side by side, one of which is shown: a tab for each, what is on it, and what can be done there.
#[derive(Debug)]
pub struct Tui {
    tabs: Vec<&'static str>,
    tab: usize,
    view: View,
    /// Which of its rows is picked, and which line is the first that is seen.
    pick: usize,
    top: usize,
    /// Whether the picked row is to be brought into sight, which scrolling past it does not ask for.
    follow: bool,
    /// Whether they went into what belongs to the picked row, and its first line that is seen: none until it was placed.
    inside: bool,
    deep: Option<usize>,
    mode: Mode,
    /// What is searched for in the text that is read.
    sought: Option<Sought>,
    /// What came of the last thing done.
    said: Option<Line>,
    /// How many letters go beside and under each other.
    size: (u16, u16),
    blink: bool,
    laid: Laid,
    canvas: Canvas,
    /// Where on the screen something can be clicked on, the first of those above each other on top.
    spots: Vec<(Rect, Spot)>,
}

/// What is on a tab.
#[derive(Debug, Clone, Default)]
pub struct View {
    /// What is seen.
    pub page: Page,
    /// What there is to see of the picked row.
    pub side: Option<Page>,
    /// What can be done.
    pub hints: Vec<Hint>,
}

/// A key that does something here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hint {
    /// The key.
    pub key: Key,
    /// The key, as it is shown.
    pub shown: &'static str,
    /// What it does.
    pub does: &'static str,
}

/// What pressing a key came to, for whoever knows what the pages are about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Did {
    /// At most something moved.
    Nothing,
    /// Another row is picked.
    Picked,
    /// This is looked for now; nothing when it is empty.
    Find(String),
    /// Another tab is to be shown.
    Tab(usize),
    /// A key of the hints was pressed, about the row that is picked.
    Act(Key),
    /// They want to go back to where they came from.
    Up,
    /// A question was answered.
    Gave(String),
    /// They are sure.
    Sure,
    /// They would rather not.
    Dropped,
    /// They want to go.
    Leave,
}

impl Tui {
    /// The smallest screen it goes on.
    pub const LEAST: (u16, u16) = (34, 12);
    /// The most of a screen that is used: whoever says how large theirs is may say anything.
    const MOST: (u16, u16) = (240, 100);

    /// One with these tabs, the first of which is shown, on a screen of this size.
    #[must_use]
    pub fn new(tabs: Vec<&'static str>, size: (u16, u16), colour: bool) -> Self {
        Self {
            tabs,
            tab: 0,
            view: View::default(),
            pick: 0,
            top: 0,
            follow: true,
            inside: false,
            deep: None,
            mode: Mode::Look,
            sought: None,
            said: None,
            size: Self::fit(size),
            blink: false,
            laid: Laid::default(),
            canvas: Canvas::new(colour),
            spots: Vec::new(),
        }
    }

    /// What is sent first.
    #[must_use]
    pub fn open() -> String {
        Canvas::open()
    }

    /// What is sent last: the screen is as it was before.
    #[must_use]
    pub fn close() -> String {
        Canvas::close()
    }

    /// What puts `text` on the clipboard of whoever sits there, where their terminal lets it.
    #[must_use]
    pub fn copy(text: &str) -> String {
        Osc::SetSelection(Selection::CLIPBOARD, text).to_string()
    }

    /// Shows this tab from its top.
    pub fn go(&mut self, tab: usize, view: View) {
        (self.tab, self.pick, self.top) = (tab, 0, 0);
        (self.inside, self.mode, self.sought) = (false, Mode::Look, None);
        self.show(view);
    }

    /// Shows this in place of what is there, with the same row picked if there is one. What is looked for stays.
    pub fn show(&mut self, view: View) {
        (self.view, self.laid) = (view, Laid::default());
        (self.deep, self.follow) = (None, true);
        // Nobody has seen yet where things are now.
        self.spots.clear();
        if !matches!(self.mode, Mode::Find(_)) {
            self.mode = Mode::Look;
        }
        self.choose(self.pick);
    }

    /// Which row is picked, of those there are.
    #[must_use]
    pub fn pick(&self) -> usize {
        self.pick
    }

    /// Picks another.
    pub fn choose(&mut self, pick: usize) {
        self.pick = pick.min(self.picks().saturating_sub(1));
        self.follow = true;
    }

    /// Shows what there is to see of the picked row.
    pub fn beside(&mut self, side: Option<Page>) {
        (self.view.side, self.deep, self.sought) = (side, None, None);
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
        self.inside = false;
    }

    /// Asks what to look for, and tells each time it changes.
    pub fn find(&mut self) {
        self.inside = false;
        self.mode = Mode::Find(Input::default());
    }

    /// Says what came of something, until the next key.
    pub fn say(&mut self, line: impl Into<Line>) {
        self.said = Some(line.into());
    }

    /// Says no more of it.
    pub fn hush(&mut self) {
        self.said = None;
    }

    /// Asks for a line of text, which is `text` to begin with.
    pub fn ask(&mut self, question: impl Into<Line>, text: &str) {
        self.mode = Mode::ask(question.into(), text);
    }

    /// Asks whether they are sure.
    pub fn sure(&mut self, question: impl Into<Line>) {
        self.mode = Mode::Sure(question.into());
    }

    /// The screen has another size.
    pub fn resize(&mut self, size: (u16, u16)) {
        self.size = Self::fit(size);
        self.follow = true;
        // What was found is on another row now.
        self.refind();
    }

    fn fit((width, height): (u16, u16)) -> (u16, u16) {
        (width.min(Self::MOST.0), height.min(Self::MOST.1))
    }

    /// Shuts the eyes of the little guy, or opens them.
    pub fn blink(&mut self, shut: bool) {
        self.blink = shut;
    }
}
