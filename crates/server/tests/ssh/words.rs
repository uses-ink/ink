//! What is said of what was typed or saved in a way ink does not read, each with what to do.

use crate::town::{Done, Town};

pub fn said(name: &str, text: &str) -> String {
    Town::new().ssh("wren", &[name], text.as_bytes()).err
}

#[test]
fn a_file_of_a_kind_ink_does_not_read_is_told_what_it_does() {
    for end in ["docx", "heic", "pages", "zip"] {
        let err = said(&format!("deck.{end}"), "x");
        let says = format!("ink does not read .{end}");
        assert!(err.contains(&says) && err.contains("pages are .md, pictures are .jpg"), "{err}");
    }
}

#[test]
fn a_kind_ink_does_not_read_is_told_over_sftp_and_scp_too() {
    let town = Town::new();
    town.write("deck.docx", "x\n");
    town.write("notes.md.txt", "x\n");
    let done = town.scp("wren", &["deck.docx"], "/");
    assert!(done.err.contains("ink does not read .docx"), "{}", done.err);
    let done = town.sftp("wren", "put notes.md.txt /notes.md.txt\n");
    assert!(done.err.contains("name it notes.md"), "{}", done.err);
}

#[test]
fn a_day_with_its_year_last_is_told_to_put_the_year_first() {
    let err = said("/26-12-2026 winter.md", "Snow.\n");
    assert!(err.contains("26-12-2026") && err.contains("write the year first") && err.contains("yyyy-mm-dd"), "{err}");
    let err = said("winter.md", "---\ndate: 26/12/2026\n---\nSnow.\n");
    assert!(err.contains("26/12/2026") && err.contains("write the year first, as yyyy-mm-dd"), "{err}");
}

#[test]
fn a_name_with_spaces_between_brackets_is_shown_as_it_is_written() {
    let err = said("hi.md", "![x](my picture.png)\n");
    assert!(err.contains("![x](<my picture.png>)"), "{err}");
}

#[test]
fn a_link_with_spaces_in_its_name_is_written_anew_with_its_title_and_words_kept() {
    for (typed, written) in [
        ("![a boat](my boat.png \"At dawn\")", "write ![a boat](<my boat.png> \"At dawn\")"),
        ("see [the [old] one](my file.md)", "write [the [old] one](<my file.md>)"),
        ("[link\nwords](my file.md)", "write [link words](<my file.md>)"),
        ("> [link\n> words](my file.md)", "write (<my file.md>)"),
    ] {
        let err = said("hi.md", &format!("{typed}\n"));
        assert!(err.contains(written), "{typed}: {err}");
    }
}

#[test]
fn the_help_of_a_date_fits_what_is_said_of_it() {
    let err = said("winter.md", "---\ndate: 26/12/2026\n---\nSnow.\n");
    assert!(err.contains("write it as the key takes it, or leave the key out"), "{err}");
    assert!(!err.contains("one of the values"), "{err}");
}

#[test]
fn the_one_invite_in_a_line_is_read() {
    let town = Town::new();
    for (name, before, after) in [("robin", "invite: ", "."), ("mira", "\u{201c}", "\u{201d}"), ("lark", "it is ", "!")]
    {
        let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
        let done = town.typed(name, &format!("{name}\r{before}{invite}{after}\r"));
        assert!(done.ok(), "{name}: {}", done.out);
    }
    let done = town.typed("finch", "finch\rtwo-words\r");
    assert!(done.out.contains("no invite in that line"), "{}", done.out);
}

#[test]
fn a_name_like_one_of_inks_own_is_asked_about() {
    for (name, meant) in [("style.css", "_styles.css"), ("ink.toml", "_ink.toml")] {
        let err = said(name, "x = 1\n");
        assert!(err.contains(&format!("did you mean {meant}?")), "{name}: {err}");
        assert!(!err.contains("does not read"), "{name}: {err}");
    }
    assert!(!said("Cargo.toml", "x = 1\n").contains("did you mean"));
}

#[test]
fn the_dashes_and_blanks_a_mail_puts_in_are_read() {
    let town = Town::new();
    for (name, dash, blank) in [("robin", "\u{2011}", "\u{a0}"), ("mira", "\u{2013}", "\t"), ("lark", " ", "\u{202f}")]
    {
        let invite = town.writers.invite(None, &mut rand::rng()).unwrap().to_string().replace('-', dash);
        let invite = if dash == " " { invite.replace(' ', blank) } else { invite };
        let done = town.typed(name, &format!("{name}\rinvite:{blank}{invite}.\r"));
        assert!(done.ok(), "{name}: {}", done.out);
    }
}

#[test]
fn a_pasted_line_without_an_invite_is_passed_over() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let pasted = "http://localhost/#join\r\r".repeat(8);
    let done = town.typed("robin", &format!("robin\r{pasted}invite: {invite}\r"));
    assert!(done.ok() && !done.out.contains("mistyped"), "{}", done.out);
    assert_eq!(done.out.matches("no invite in that line").count(), 8, "{}", done.out);
}

#[test]
fn a_line_with_no_invite_in_it_costs_no_try() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let stray = "my invite\r".repeat(9);
    let done = town.typed("robin", &format!("robin\r{stray}{invite}\r"));
    assert!(done.ok(), "{}", done.out);
    assert_eq!(done.out.matches("no invite in that line: it is four words").count(), 9, "{}", done.out);
}

#[test]
fn an_invite_at_the_end_of_a_long_line_is_read() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let story = "i made you a place to write, and you get in with this: ".repeat(3);
    let done = town.typed("robin", &format!("robin\r{story}{invite}.\r"));
    assert!(done.ok(), "{}", done.out);
}

#[test]
fn after_an_undo_the_way_one_step_further_is_told() {
    let town = Town::new();
    assert!(town.ssh("wren", &["a.md"], b"One.\n").ok());
    let only = town.ssh("wren", &["undo"], b"");
    assert!(only.ok() && !only.err.contains("one more step back"), "{}", only.err);
    assert!(town.ssh("wren", &["undo"], b"").ok());
    for text in ["Two.\n", "Three.\n", "Four.\n"] {
        assert!(town.ssh("wren", &["a.md"], text.as_bytes()).ok());
    }
    let further = |done: Done| {
        let (_, after) = done.err.split_once("for one more step back: ssh localhost undo ").expect(&done.err);
        after.split_whitespace().next().unwrap().to_owned()
    };
    let kept = || town.folder("wren").remove("a.md").flatten().unwrap();
    let steps = further(town.ssh("wren", &["undo"], b""));
    assert_eq!(kept(), b"Three.\n");
    let steps = further(town.ssh("wren", &["undo", &steps], b""));
    assert_eq!(kept(), b"Two.\n");
    assert!(town.ssh("wren", &["undo", &steps], b"").ok());
    assert_eq!(kept(), b"One.\n");
}

#[test]
fn what_is_not_done_says_so() {
    let town = Town::new();
    for (command, says) in [
        ("rsync -r . /", "run rsync on your own computer"),
        ("git-receive-pack x", "push to / and no folder"),
        ("git-upload-pack /", "sends none back"),
        ("git-lfs-authenticate / upload", "no files for Git LFS"),
        ("notes/", "name a file"),
    ] {
        let done = town.ssh("wren", &[command], b"");
        assert!(done.code != 0 && done.err.contains(says), "{command}: {}", done.err);
    }
    let empty = town.ssh("wren", &["hi.md"], b"");
    assert_eq!((empty.code, empty.err.as_str()), (1, "\u{d7} nothing came in, so hi.md is as it was\n"));
}
