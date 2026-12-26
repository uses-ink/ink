use std::fmt::Write as _;

use anstyle_hyperlink::Hyperlink;
use ratatui_core::buffer::{Buffer, Cell};
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Modifier};
use termina::OneBased;
use termina::escape::csi::{Csi, Cursor, DecPrivateMode, DecPrivateModeCode, Edit, EraseInDisplay, Mode};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr as _};

/// What is on someone's screen, so that only what changes is sent.
#[derive(Debug)]
pub struct Canvas {
    shown: Frame,
    colour: bool,
}

/// All that a screen shows at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub letters: Buffer,
    pub links: Vec<Link>,
    /// Where the cursor is: where one types, on the picked row, or else where reading begins, for what reads or enlarges
    /// the screen follows it. Only a screen too small has none.
    pub cursor: Option<(u16, u16)>,
}

/// Letters of one line that lead somewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub x: u16,
    pub y: u16,
    pub wide: u16,
    pub to: String,
}

impl Link {
    fn holds(&self, x: u16, y: u16) -> bool {
        self.y == y && (self.x..self.x.saturating_add(self.wide)).contains(&x)
    }
}

impl Frame {
    pub fn new((width, height): (u16, u16)) -> Self {
        Self { letters: Buffer::empty(Rect::new(0, 0, width, height)), links: Vec::new(), cursor: None }
    }

    /// Makes the letters under a link that `next` has not differ from any, so that they are sent again.
    fn forget(&mut self, next: &Self) {
        let gone =
            |old: &[Link], new: &[Link]| old.iter().filter(|link| !new.contains(link)).cloned().collect::<Vec<_>>();
        for Link { x, y, wide, .. } in [gone(&self.links, &next.links), gone(&next.links, &self.links)].concat() {
            for x in x..x.saturating_add(wide) {
                if let Some(cell) = self.letters.cell_mut((x, y)) {
                    // No letter of a page is ever hidden.
                    cell.modifier.insert(Modifier::HIDDEN);
                }
            }
        }
    }

    /// Makes the letters after a joined sign that is new in `next` differ from any: a terminal that draws its parts one by
    /// one puts them over those.
    fn spill(&mut self, next: &Self) {
        let joined = next.letters.content.iter().enumerate().filter(|(_, cell)| cell.symbol().chars().nth(1).is_some());
        for (nth, cell) in joined {
            let (x, y) = next.letters.pos_of(nth);
            if self.letters.cell((x, y)) == Some(cell) {
                continue;
            }
            let apart: usize = cell.symbol().chars().filter_map(UnicodeWidthChar::width).sum();
            for x in (x..next.letters.area.right()).take(apart).skip(cell.symbol().width()) {
                if let Some(cell) = self.letters.cell_mut((x, y)) {
                    cell.modifier.insert(Modifier::HIDDEN);
                }
            }
        }
    }
}

impl Canvas {
    /// Clicks and the wheel are told, in the way that has no last column. Moving is not: text can still be marked with shift.
    const MOUSE: [DecPrivateModeCode; 2] = [DecPrivateModeCode::MouseTracking, DecPrivateModeCode::SGRMouse];

    pub fn new(colour: bool) -> Self {
        Self { shown: Frame::new((0, 0)), colour }
    }

    /// Takes the screen over: what was on it comes back with [`Self::close`].
    pub fn open() -> String {
        let mouse = Self::MOUSE.map(Self::set).concat();
        Self::set(DecPrivateModeCode::ClearAndEnableAlternateScreen)
            + &mouse
            + &Self::set(DecPrivateModeCode::BracketedPaste)
    }

    /// Gives the screen back as it was.
    pub fn close() -> String {
        let mouse = Self::MOUSE.map(Self::reset).concat();
        mouse
            + &Self::reset(DecPrivateModeCode::BracketedPaste)
            + &Self::set(DecPrivateModeCode::ShowCursor)
            + &Self::reset(DecPrivateModeCode::ClearAndEnableAlternateScreen)
    }

    /// Forgets what is shown, so that the next paint sends all of it.
    pub fn forget(&mut self) {
        self.shown = Frame::new((0, 0));
    }

    /// What makes the screen show `next`; nothing when it does already.
    pub fn paint(&mut self, next: Frame) -> String {
        if self.shown == next {
            return String::new();
        }
        let mut out = Self::set(DecPrivateModeCode::SynchronizedOutput) + &Self::reset(DecPrivateModeCode::ShowCursor);
        let size = next.letters.area;
        if self.shown.letters.area != size {
            self.shown = Frame::new((size.width, size.height));
            out += &Csi::Edit(Edit::EraseInDisplay(EraseInDisplay::EraseDisplay)).to_string();
        }
        self.shown.forget(&next);
        self.shown.spill(&next);
        let mut at = None;
        let mut style = anstyle::Style::new();
        let mut link: Option<&str> = None;
        for (x, y, cell) in self.shown.letters.diff_iter(&next.letters) {
            // What takes no colour may show the address of a link as it is written.
            let leads = next.links.iter().find(|link| self.colour && link.holds(x, y)).map(|link| link.to.as_str());
            if leads != link {
                let to = |link: Option<&str>| link.map(|link| Hyperlink::with_url(link.to_owned()));
                out += &to(link).map(|old| format!("{old:#}")).unwrap_or_default();
                out += &to(leads).map(|new| new.to_string()).unwrap_or_default();
                link = leads;
            }
            if at != Some((x, y)) {
                out += &Self::go(x, y);
            }
            let wanted = self.style(cell);
            if wanted != style {
                // A string takes all that is written to it.
                let _ = write!(out, "{style:#}{wanted}");
                style = wanted;
            }
            out += cell.symbol();
            let wide = u16::try_from(cell.symbol().width()).unwrap_or(1);
            // Where the cursor is after a joined sign is for each terminal to say.
            at = (cell.symbol().chars().count() == 1).then_some((x + wide, y));
        }
        let _ = write!(out, "{style:#}");
        out += &link.map(|link| format!("{:#}", Hyperlink::with_url(link.to_owned()))).unwrap_or_default();
        if let Some((x, y)) = next.cursor {
            out += &(Self::go(x, y) + &Self::set(DecPrivateModeCode::ShowCursor));
        }
        self.shown = next;
        out + &Self::reset(DecPrivateModeCode::SynchronizedOutput)
    }

    fn style(&self, cell: &Cell) -> anstyle::Style {
        // Fainter letters are a colour too, and the first that nobody can read.
        let faint = if self.colour { Modifier::empty() } else { Modifier::DIM };
        let style = anstyle::Style::new().effects(cell.modifier.difference(faint).into());
        let colour = Some(cell.fg).filter(|colour| self.colour && *colour != Color::Reset);
        style.fg_color(colour.map(Into::into))
    }

    fn go(x: u16, y: u16) -> String {
        let at = |zero| OneBased::from_zero_based(zero);
        Csi::Cursor(Cursor::Position { line: at(y), col: at(x) }).to_string()
    }

    fn set(code: DecPrivateModeCode) -> String {
        Csi::Mode(Mode::SetDecPrivateMode(DecPrivateMode::Code(code))).to_string()
    }

    fn reset(code: DecPrivateModeCode) -> String {
        Csi::Mode(Mode::ResetDecPrivateMode(DecPrivateMode::Code(code))).to_string()
    }
}
