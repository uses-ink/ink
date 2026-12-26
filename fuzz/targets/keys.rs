#![no_main]
//! Any bytes from a terminal, to the pages one moves around in and to a line typed at a prompt: what is typed is
//! never taken for more than a letter, and nothing of it can steer the terminal.

use ink_server::fuzz;
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use show::{Columns, Page};
use tui::{Did, Hint, Key, Keys, Tui, View};

#[derive(Debug, Arbitrary)]
enum Op<'a> {
    Bytes(&'a [u8]),
    /// Time passes, so that an escape that is kept is a key.
    Passed,
    Resize(u16, u16),
    Show(u8),
    Beside(u8),
    Find,
    Ask,
    Sure,
    Enter,
}

fn page(rows: u8) -> Page {
    let rows = (0..rows % 64).map(|at| [format!("{at}.md"), "\u{4e16} published".to_owned()]);
    Page::default().line("notes").picks(Columns::plain(rows))
}

/// Only what ink itself writes to move about: no other control character gets through.
fn check(sent: &str) {
    let mut left = sent.chars();
    while let Some(c) = left.next() {
        if c == '\u{1b}' {
            assert_eq!(left.next(), Some('['), "an escape that is not ink's");
        } else {
            assert!(!c.is_control(), "a control character {c:?}");
        }
    }
}

fuzz_target!(|session: ((u16, u16), Vec<Op<'_>>)| {
    let (size, ops) = session;
    let mut tui = Tui::new(vec!["files", "stats", "invites"], size, false);
    let mut keys = Keys::default();
    let hints = vec![Hint { key: Key::Char('d'), shown: "d", does: "delete" }];
    tui.go(0, View { page: page(3), side: None, hints: hints.clone() });
    for op in ops.iter().take(64) {
        let typed = match op {
            Op::Bytes(bytes) => {
                for line in fuzz::typed(bytes) {
                    assert!(line.len() <= 100 && line.chars().all(|c| c == ' ' || c.is_ascii_graphic()));
                }
                keys.read(bytes)
            }
            Op::Passed => keys.passed(),
            Op::Resize(width, height) => {
                tui.resize((*width, *height));
                Vec::new()
            }
            Op::Show(rows) => {
                tui.show(View { page: page(*rows), side: None, hints: hints.clone() });
                Vec::new()
            }
            Op::Beside(rows) => {
                tui.beside(Some(page(*rows)), hints.clone());
                Vec::new()
            }
            Op::Find => {
                tui.find();
                Vec::new()
            }
            Op::Ask => {
                tui.ask("name it", "a.md");
                Vec::new()
            }
            Op::Sure => {
                tui.sure("delete it?");
                Vec::new()
            }
            Op::Enter => {
                tui.enter();
                Vec::new()
            }
        };
        for key in typed.into_iter().take(64) {
            match tui.press(key) {
                Did::Tab(tab) => tui.go(tab, View { page: page(5), side: None, hints: hints.clone() }),
                Did::Find(text) | Did::Gave(text) => {
                    assert!(text.chars().count() <= 400);
                    tui.say(model::Visible::line(&text));
                }
                Did::Nothing | Did::Picked | Did::Act(_) | Did::Up | Did::Sure | Did::Dropped | Did::Leave => {}
            }
        }
        let sent = tui.draw();
        // A frame is at most so many letters, each with its place and its tone.
        assert!(sent.len() <= 240 * 100 * 32, "a frame of {} bytes", sent.len());
        check(&sent);
    }
});
