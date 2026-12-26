//! What a visit says of what is done from another computer meanwhile.

use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use tokio::io::AsyncWriteExt as _;

use super::town;
use crate::caller::{sftp, wren};
use crate::seat::Seat;

#[test]
fn one_who_reads_a_file_is_told_that_it_changed_and_nothing_moves() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2\r").see("From a pipe.");
    assert!(town.ssh("wren", &["hi.md"], b"# Hi\n\nFrom another one.\n").ok());
    let told = seat.see("changed meanwhile: esc shows it");
    assert!(told.contains("From a pipe.") && !told.contains("another one"), "{told}");
    // It is said as long as it is so, and a file that comes before theirs does not take its place.
    assert!(town.ssh("wren", &["a.md"], b"First.\n").ok());
    seat.press("j").see("esc shows it");
    let now = seat.press("\x1b").see("From another one.");
    assert!(now.contains("q back") && !now.contains("meanwhile"), "{now}");
    seat.press("d").see("delete hi.md?");
    assert!(town.ssh("wren", &["rm", "hi.md"], b"").ok());
    let asked = seat.see("moved or deleted meanwhile: esc goes back");
    assert!(asked.contains("delete hi.md?") && asked.contains("From another one."), "{asked}");
    let now = seat.press("\x1b").see("q leave");
    assert!(!now.contains("hi.md") && !now.contains("meanwhile"), "{now}");
}

#[test]
fn what_is_shown_anew_is_at_the_same_line_and_in_the_same_search() {
    let town = town();
    let long = (1..=200).map(|nth| format!("row {nth}.\n\n")).collect::<Vec<_>>().concat();
    assert!(town.ssh("wren", &["hi.md"], long.as_bytes()).ok());
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2\r").see("row 1.");
    seat.press("/row 150.\r").see("n next");
    seat.press("\x1b[6~").see("row 162.");
    let anew = long.replace("row 160.", "row 160, anew.");
    assert!(town.ssh("wren", &["hi.md"], anew.as_bytes()).ok());
    // The same place, and the same search, from where they had read on.
    let before = seat.see("esc shows it");
    let top = |screen: &str| screen.lines().find(|line| line.contains("row ")).map(str::to_owned);
    let now = seat.press("\x1b").see("row 160, anew.");
    assert_eq!(top(&now), top(&before), "{now}");
    seat.press("n").see("row 150.");
}

#[test]
fn e_reads_anew_what_came_meanwhile_and_esc_goes_back_from_it() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2\r").see("From a pipe.");
    assert!(town.ssh("wren", &["hi.md"], b"# Hi\n\nFrom another one.\n").ok());
    seat.press("j").see("esc shows it");
    let shown = seat.press("e").see("copy the line that fetches it");
    assert!(shown.contains("another one") && !shown.contains("meanwhile"), "{shown}");
    seat.press("\x1b").see("q leave");
}

#[test]
fn a_folder_is_not_deleted_with_what_was_saved_in_it_since_one_was_asked() {
    let town = town();
    assert!(town.ssh("wren", &["/notes/deep/b.md"], b"First.\n").ok());
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("all you sent");
    seat.press("j").see("\u{203a} notes/");
    // One session that stays open, and saves the same file twice before anything is built.
    let (_caller, session) = town.runtime.block_on(async {
        let caller = wren(&town).await;
        let session = SftpSession::new(sftp(&caller).await.unwrap().into_stream()).await.unwrap();
        (caller, session)
    });
    let save = |text: &[u8]| {
        town.runtime.block_on(async {
            let flags = OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE;
            let mut file = session.open_with_flags("notes/deep/b.md", flags).await.unwrap();
            file.write_all(text).await.unwrap();
            file.shutdown().await.unwrap();
        });
    };
    save(b"Second.\n");
    seat.press("d").see("delete notes?");
    save(b"The third one.\n");
    seat.press("y").see("it changed meanwhile. delete notes?");
    assert_eq!(town.folder("wren")["notes/deep/b.md"].as_deref(), Some(b"The third one.\n".as_slice()));
    seat.press("y").see("notes is deleted");
}
