//! What is in the folder of a visit, and what is done there.

use std::path::Path;

use libfuzzer_sys::arbitrary::{self, Arbitrary};

/// Names a folder may have, and some that steer a terminal if they are let.
const NAMES: [&str; 14] = [
    "a.md",
    "d/b.md",
    "d/e/c.md",
    "_ink.toml",
    "p.jpg",
    "_h/x.md",
    "index.md",
    "a long name that goes on and on and on past what a narrow screen can hold at all.md",
    "\u{202e}gnp.md",
    "[31337m.md",
    "漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字.md",
    "👨\u{200d}👩\u{200d}👧🏳\u{fe0f}\u{200d}🌈.md",
    "e\u{301}\u{301}\u{301}.md",
    "new.txt",
];

/// Pieces of texts: what steers a terminal, what is wide, and what a build has something to say about.
const PIECES: [&str; 20] = [
    "\n",
    "# ",
    "text ",
    "\u{1b}]0;31337\u{7}",
    "\u{1b}[31337m",
    "\u{9b}31337m",
    "\u{9d}31337\u{9c}",
    "\u{1b}\\",
    "\r",
    "\t",
    "\u{202e}",
    "\u{2028}",
    "---\ntitle: ",
    "](gone.md)",
    "[a](",
    "漢字",
    "👨\u{200d}👩\u{200d}👧",
    "\u{301}",
    "date: 2999-01-01\n",
    "![p](p.jpg)",
];

/// Keys as terminals send them.
const KEYS: [&str; 34] = [
    "1", "2", "3", "4", "5", "6", "j", "k", "\r", "\x1b", "\x7f", "y", "n", "r", "d", "u", "c", "a", "/", "?", "g",
    "G", " ", "\t", "\x1b[Z", "\x1b[A", "\x1b[B", "\x1b[C", "\x1b[D", "\x1b[5~", "\x1b[6~", "\x15", "\x17", "q",
];

#[derive(Debug, Arbitrary)]
pub enum Text<'a> {
    Piece(u8),
    Any(&'a str),
}

impl Text<'_> {
    fn of(all: &[Self]) -> String {
        let one = |text: &Self| match *text {
            Self::Piece(at) => PIECES[usize::from(at) % PIECES.len()],
            Self::Any(any) => any,
        };
        all.iter().take(32).map(one).collect()
    }
}

#[derive(Debug, Arbitrary)]
pub struct File<'a> {
    name: u8,
    more: Option<&'a str>,
    text: Vec<Text<'a>>,
}

impl File<'_> {
    fn path(&self) -> String {
        let name = NAMES[usize::from(self.name) % NAMES.len()];
        self.more.map_or_else(|| name.to_owned(), |more| format!("{more}{name}"))
    }

    /// Puts it there, if a folder of ink can hold such a path.
    pub fn write(&self, folder: &Path) {
        let Ok(path) = self.path().parse::<model::Path>() else { return };
        let at = folder.join(path.as_str());
        // A name may be too long for the disk, or a file may be where a folder would be.
        if at.parent().is_some_and(|parent| std::fs::create_dir_all(parent).is_ok()) {
            let _ = std::fs::write(at, Text::of(&self.text));
        }
    }
}

#[derive(Debug, Arbitrary)]
pub enum Step<'a> {
    Press(Vec<u8>),
    /// Text as a terminal pastes it.
    Paste(Vec<Text<'a>>),
    Raw(&'a [u8]),
    /// A click or a turn of the wheel.
    Mouse(u8, u8, u8),
    Resize(u8, u8),
    Send(u8, Vec<Text<'a>>),
}

impl Step<'_> {
    /// Ctrl-L, which is answered as another size is, at the size before: it is not sent, or the two could not be told
    /// apart.
    const REDRAW: u8 = 0x0c;

    /// What the terminal sends.
    pub fn bytes(&self) -> Option<Vec<u8>> {
        let mut bytes = match self {
            Self::Press(keys) => {
                keys.iter().take(16).map(|&at| KEYS[usize::from(at) % KEYS.len()]).collect::<String>().into_bytes()
            }
            Self::Paste(text) => Text::of(text).into_bytes(),
            Self::Raw(bytes) => bytes.to_vec(),
            &Self::Mouse(button, x, y) => {
                let button = [0, 64, 65][usize::from(button) % 3];
                format!("\x1b[<{button};{};{}M", u16::from(x) + 1, u16::from(y) + 1).into_bytes()
            }
            Self::Resize(..) | Self::Send(..) => return None,
        };
        bytes.retain(|&byte| byte != Self::REDRAW);
        Some(bytes)
    }

    pub fn size(&self) -> Option<(u32, u32)> {
        match *self {
            Self::Resize(columns, rows) => Some((columns.into(), u32::from(rows % 128))),
            _ => None,
        }
    }

    pub fn upload(&self) -> Option<(String, &[u8])> {
        let Self::Send(name, text) = self else { return None };
        let name = NAMES[usize::from(*name) % NAMES.len()];
        Some((format!("/{name}"), text.first().map_or(&b"x"[..], Text::bytes)))
    }
}

impl Text<'_> {
    fn bytes(&self) -> &[u8] {
        match *self {
            Self::Piece(at) => PIECES[usize::from(at) % PIECES.len()].as_bytes(),
            Self::Any(any) => any.as_bytes(),
        }
    }
}
