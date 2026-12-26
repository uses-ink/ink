//! A visit at the widths people have: what one is to type is whole on every screen of it.

use std::num::NonZeroU16;
use std::time::Duration;

use russh::ChannelMsg;
use tokio::time::timeout;

use crate::caller::wren;
use crate::town::Town;

/// What is on the screen of one so wide, after each of these keys, once nothing more comes.
async fn screens(town: &Town, columns: u16, keys: &[&str]) -> Vec<String> {
    let caller = wren(town).await;
    let mut channel = caller.channel_open_session().await.unwrap();
    channel.request_pty(false, "xterm-256color", columns.into(), 30, 0, 0, &[]).await.unwrap();
    channel.request_shell(true).await.unwrap();
    let mut screen = vt100::Parser::new(NonZeroU16::new(30).unwrap(), NonZeroU16::new(columns).unwrap(), 0);
    let mut seen = Vec::new();
    for key in keys {
        channel.data_bytes(key.as_bytes().to_vec()).await.unwrap();
        // The first byte may take a build; after it, a lull is the end of a frame.
        let mut wait = Duration::from_millis(900);
        while let Ok(Some(message)) = timeout(wait, channel.wait()).await {
            if let ChannelMsg::Data { data: bytes } = message {
                screen.process(&bytes);
                wait = Duration::from_millis(200);
            }
        }
        seen.push(screen.screen().contents());
    }
    seen
}

#[test]
fn no_command_is_cut_at_any_width() {
    let empty = Town::new();
    let full = Town::new();
    full.ssh("wren", &["gears.md"], b"Gears, and [a way](gone.md) to nowhere.\n");
    for town in [&empty, &full] {
        let keys = ["", "2", "3", "4"];
        let visit = |columns| screens(town, columns, &keys);
        let (narrow, usual, wide) = town.runtime.block_on(async { tokio::join!(visit(40), visit(80), visit(100)) });
        for (columns, seen) in [(40, narrow), (80, usual), (100, wide)] {
            whole(columns, &seen);
        }
    }
}

/// Fails where a command on one of these screens has letters left out, or none is on any.
fn whole(columns: u16, seen: &[String]) {
    let commands = |line: &&str| ["rsync", "ssh ", "scp ", "echo ", "localhost"].iter().any(|it| line.contains(it));
    let lines = seen.iter().flat_map(|screen| screen.lines()).flat_map(|line| line.split('\u{2502}'));
    let lines: Vec<&str> = lines.filter(commands).collect();
    assert!(!lines.is_empty(), "no command at {columns}: {seen:#?}");
    let cut: Vec<_> = lines.iter().filter(|line| line.contains('\u{2026}')).collect();
    assert!(cut.is_empty(), "cut at {columns}: {cut:#?}");
}
