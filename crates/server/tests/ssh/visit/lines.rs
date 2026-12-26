//! The two lines a visit gives for a file, to change it at home.

use std::process::Command;

use model::{Gate, Path, Quoted};

use super::town;
use crate::seat::Seat;
use crate::town::Town;

/// Runs a line as a shell reads it, in this folder, with an `scp` that finds the server of the test and goes the old way
/// unless the line asks for another, as one before OpenSSH 9 does.
fn pasted(town: &Town, home: &std::path::Path, line: &str) {
    let client = town.client("scp", "wren");
    let options = client.get_args().map(|word| word.to_str().unwrap());
    let words: Vec<&str> =
        ["command", "scp"].into_iter().chain(options).chain(["-o", "HostName=127.0.0.1", "-O"]).collect();
    let script = format!("scp() {{ {} \"$@\"; }}\n{line}\n", Quoted::line(&words));
    let done = Command::new("sh").args(["-c", &script]).current_dir(home).output().unwrap();
    assert!(done.status.success(), "{line}: {}", String::from_utf8_lossy(&done.stderr));
}

#[test]
fn the_lines_work_as_pasted_whatever_the_file_is_called() {
    let town = Town::new();
    let names = [
        "my notes.md",
        "it's $HOME `id` \"x\".md",
        "a dir/[1] (b) {c,d}*?.md",
        "a dir/b c's [2]/e;f&g|h.md",
        "-x.md",
        "a:b.md",
        "#h !i ~j.md",
        "עברית.md",
    ];
    for name in names {
        town.write(&format!("up/{name}"), "One.\n");
    }
    let sent = town.scp("wren", &["-r", "up/."], "/");
    assert!(sent.ok(), "{}", sent.err);
    let gate = Gate::new(&"http://localhost".parse().unwrap(), 22);
    for (nth, name) in names.into_iter().enumerate() {
        let path: Path = name.parse().unwrap();
        let home = town.temp.path().join(format!("home-{nth}"));
        std::fs::create_dir(&home).unwrap();
        pasted(&town, &home, &gate.bring(std::slice::from_ref(&path), None));
        let here = home.join(path.name());
        assert_eq!(std::fs::read_to_string(&here).unwrap(), "One.\n", "{name}");
        std::fs::write(&here, "Two.\n").unwrap();
        pasted(&town, &home, &gate.back(&path));
        assert_eq!(town.folder("wren").get(name).cloned().flatten().as_deref(), Some(b"Two.\n".as_slice()), "{name}");
    }
    let files = town.folder("wren").into_values().flatten().count();
    assert_eq!(files, names.len(), "one landed beside where it came from");
}

#[test]
fn e_on_a_file_shows_both_and_copies_one_after_the_other() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("all you sent");
    let shown = seat.press("e").see("copy the line that fetches it");
    assert!(shown.contains("scp -p localhost:/hi.md .") && shown.contains("scp hi.md localhost:/"), "{shown}");
    seat.press("e").see("copy the line that sends it back");
    seat.press("e").see("copy the line that fetches it");
    let keys = seat.press("?").see("on this page");
    assert!(keys.contains("edit"), "{keys}");
    // A folder is not one file to send back.
    seat.press("\x1b").see("q back");
    seat.press("\x1b").see("q leave");
    let on_folder = seat.press("j").see("\u{203a} notes/");
    assert!(!on_folder.contains("e edit"), "{on_folder}");
}

#[test]
fn e_on_a_warning_stays_at_its_line() {
    let town = town();
    let rows = (1..=60).map(|nth| format!("row {nth}.\n\n")).collect::<Vec<_>>().concat();
    assert!(town.ssh("wren", &["hi.md"], format!("{rows}[It](gone.md).\n").as_bytes()).ok());
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.see("to fix");
    let shown = seat.press("e").see("copy the line that fetches it");
    assert!(shown.contains("scp -p localhost:/hi.md .") && shown.contains("[It](gone.md)"), "{shown}");
    seat.press("\x1b").see("q leave");
    let again = seat.press("\r").see("[It](gone.md)");
    assert!(!again.contains("row 1."), "{again}");
}

#[test]
fn a_line_to_copy_is_set_in_no_further_than_the_text() {
    let town = town();
    // With its line it is 76 letters, of the 80 there are.
    let name = format!("{}.md", "a".repeat(53));
    assert!(town.ssh("wren", &[&name], b"Long.\n").ok());
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("all you sent");
    let shown = seat.press("e").see("copy the line that fetches it");
    assert!(shown.contains(&format!("scp -p localhost:/{name} .")), "{shown}");
}
