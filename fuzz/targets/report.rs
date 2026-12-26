#![no_main]
//! The bytes of a folder to what a writer is shown of its build: the drawn report on narrow and wide terminals, the
//! drawn failure when there is none, and the lines of `--json`. Nothing panics, no text steers a terminal, every note
//! is at letters of its file, a draft is never published, and what an old editor does to a file (a byte order mark,
//! other ends of lines) changes nothing of what is said or where.
//!
//! The input is one file after another, a zero byte between: the settings, a page, the settings of a folder, the
//! stylesheet, a second page, and the name of a third. The last byte says what the old editor did.

#![expect(clippy::unwrap_used, reason = "a target: a panic is what it finds")]

#[path = "report/old.rs"]
mod old;
#[path = "report/seen.rs"]
mod seen;
#[expect(dead_code, reason = "a target uses what it needs of it")]
mod within;

use libfuzzer_sys::fuzz_target;
use old::Old;
use seen::Seen;

fuzz_target!(|bytes: &[u8]| {
    let Some((&how, bytes)) = bytes.split_last() else { return };
    let chunks: Vec<&[u8]> = bytes.split(|&byte| byte == 0).collect();
    let seen = Seen::of(&chunks);
    if let Some(old) = Old::of(how) {
        // The last is a name, not a file.
        let file = |(at, chunk): (usize, &&[u8])| if at < 5 { old.edit(chunk) } else { chunk.to_vec() };
        let edited: Vec<Vec<u8>> = chunks.iter().enumerate().map(file).collect();
        let edited: Vec<&[u8]> = edited.iter().map(Vec::as_slice).collect();
        assert_eq!(Seen::of(&edited), seen, "{old:?} changes what is said");
    }
});
