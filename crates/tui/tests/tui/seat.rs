use std::num::NonZeroU16;

use ink_tui::{Did, Hint, Key, Keys, Tui, View};
use show::{Columns, Line, Page, Tone};
use vt100::Parser;

const TABS: [&str; 3] = ["site", "files", "help"];

fn letters(count: u16) -> NonZeroU16 {
    NonZeroU16::try_from(count).unwrap_or(NonZeroU16::MIN)
}

/// Someone at a terminal.
pub struct Seat {
    pub tui: Tui,
    keys: Keys,
    pub screen: Parser,
}

impl Seat {
    pub fn new((width, height): (u16, u16)) -> Self {
        let mut screen = Self::terminal((width, height));
        screen.process(b"what was there");
        screen.process(Tui::open().as_bytes());
        Self { tui: Tui::new(TABS.to_vec(), (width, height), true), keys: Keys::default(), screen }
    }

    /// A terminal of this size, with nothing on it.
    pub fn terminal((width, height): (u16, u16)) -> Parser {
        Parser::new(letters(height), letters(width), 0)
    }

    pub fn files(names: &[&str]) -> View {
        let rows = names.iter().map(|name| [Line::from((*name).to_owned()), Tone::Quiet.say("1 kB").into()]).collect();
        let hints = vec![
            Hint { key: Key::Enter, shown: "enter", does: "open" },
            Hint { key: Key::Char('d'), shown: "d", does: "delete" },
        ];
        View { page: Page::default().line(Tone::Ink.say("files")).picks(Columns(rows)), side: None, hints }
    }

    pub fn press(&mut self, bytes: &[u8]) -> Vec<Did> {
        let mut keys = self.keys.read(bytes);
        // Time goes by between what one of these presses and the next.
        keys.extend(self.keys.passed());
        keys.into_iter().map(|key| self.tui.press(key)).collect()
    }

    pub fn see(&mut self) -> String {
        let drawn = self.tui.draw();
        self.screen.process(drawn.as_bytes());
        self.screen.screen().contents()
    }
}

impl Seat {
    /// A list with something to see of its first row.
    pub fn pair() -> View {
        let text = (0..40).fold(Page::default().line("about.md"), |page, nth| page.line(format!("line {nth}")));
        View { side: Some(text), ..Seat::files(&["about.md", "notes/"]) }
    }
}
