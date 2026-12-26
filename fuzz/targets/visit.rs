#![no_main]
//! A visit: a terminal of any size, any keys and pasted text, over a folder of any names and files. The server does
//! not panic, every key is read before the next size is answered, no line runs past the terminal, and a terminal is
//! sent nothing that ink did not mean: no name and no text steers it.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic, reason = "a target: a panic is what it finds")]

#[expect(clippy::unwrap_used, reason = "a target may panic")]
mod press;
#[path = "visit/screen.rs"]
mod screen;
#[path = "visit/steps.rs"]
mod steps;
#[path = "session/town.rs"]
mod town;
#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

use std::time::Duration;

use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use russh::ChannelMsg;
use russh::client::Msg;
use screen::Screen;
use steps::{File, Step};
use town::{RUNTIME, Town};
use within::Within;

#[derive(Debug, Arbitrary)]
struct Input<'a> {
    files: Vec<File<'a>>,
    size: (u8, u8),
    colour: bool,
    steps: Vec<Step<'a>>,
}

/// How long an answer may take.
const PATIENCE: Duration = Duration::from_secs(8);

fuzz_target!(|input: Input<'_>| {
    let within = Within::new();
    let folder = within.path("ink/writers/wren/folder");
    std::fs::create_dir_all(&folder).unwrap();
    for file in input.files.iter().take(6) {
        file.write(folder.as_std_path());
    }
    RUNTIME.block_on(look(&within, &input));
    within.check("ink/writers/wren/folder", &["ink"]);
});

/// Comes in with a terminal and does each step, until the visit ends.
async fn look(within: &Within, input: &Input<'_>) {
    let town = Town::open(within, PATIENCE * 8).await;
    let mut channel = town.caller.channel_open_session().await.unwrap();
    let (mut columns, mut rows) = (u32::from(input.size.0), u32::from(input.size.1 % 128));
    channel.request_pty(false, "xterm", columns, rows, 0, 0, &[]).await.unwrap();
    if !input.colour {
        channel.set_env(false, "NO_COLOR", "1").await.unwrap();
    }
    channel.request_shell(false).await.unwrap();
    let mut screen = Screen::new(columns, rows);
    let mut open = screen.answer(&mut channel, PATIENCE).await;
    for step in input.steps.iter().take(24) {
        if !open {
            break;
        }
        if let Some(bytes) = step.bytes() {
            open = channel.data_bytes(bytes).await.is_ok();
        }
        if let Some((path, text)) = step.upload() {
            send(&town, &path, text).await;
        }
        // Another size is answered with all of the screen anew, so this is also how one knows that the keys before
        // it were read.
        let (wide, high) = step.size().unwrap_or((columns, rows));
        (columns, rows) = (wide, if screen.has(wide, high) { Screen::other(high) } else { high });
        open = open && channel.window_change(columns, rows, 0, 0).await.is_ok();
        screen.resize(columns, rows);
        open = open && screen.answer(&mut channel, PATIENCE).await;
    }
    if open {
        end(&mut channel).await;
        while screen.answer(&mut channel, PATIENCE).await {}
    }
    screen.check();
    town.close().await;
}

/// Leaves, as one does from anywhere, and hangs up: what was typed before may have left half a key, which takes the
/// next one with it.
async fn end(channel: &mut russh::Channel<Msg>) {
    let _ = channel.data_bytes(vec![0x03]).await;
    let _ = channel.eof().await;
}

/// A file sent from another computer meanwhile.
async fn send(town: &Town, path: &str, text: &[u8]) {
    let Ok(mut other) = town.caller.channel_open_session().await else { return };
    other.exec(false, path.as_bytes()).await.unwrap();
    let _ = other.data_bytes(text.to_vec()).await;
    let _ = other.eof().await;
    let through = async { while !matches!(other.wait().await, None | Some(ChannelMsg::Close)) {} };
    assert!(tokio::time::timeout(PATIENCE, through).await.is_ok(), "{path} was not answered");
}
