use super::{Key, Keys};

#[test]
fn a_key_is_read_however_a_terminal_sends_it() {
    let read = |bytes: &[u8]| Keys::default().read(bytes);
    assert_eq!(read(b"\x1b[A\x1bOB\x1b[C\x1b[D"), [Key::Up, Key::Down, Key::Right, Key::Left]);
    assert_eq!(read(b"q\r\x7f\t\x1b[Z"), [Key::Char('q'), Key::Enter, Key::Backspace, Key::Next, Key::Before]);
    let mut keys = Keys::default();
    assert_eq!(keys.read(b"\x1b"), [], "it may be the start of a key");
    assert!(keys.waits());
    assert_eq!(keys.passed(), [Key::Escape]);
    assert!(!keys.waits() && keys.passed().is_empty());
    assert_eq!(read(b"\x03\x04"), [Key::Stop, Key::Stop]);
    assert_eq!(read(b"\x0c"), [Key::Redraw]);
    assert_eq!(read(b"\x15\x17"), [Key::Clear, Key::Word]);
    // The letters that mean something with control are letters without it.
    assert_eq!(read(b"cduwhjm"), "cduwhjm".chars().map(Key::Char).collect::<Vec<_>>());
    assert_eq!(read(b"\x08\x0a"), [Key::Backspace, Key::Enter]);
    assert_eq!(read(b"\x01\x1bx"), [], "control or alt with another letter does nothing");
    assert_eq!(read("\u{e9}".as_bytes()), [Key::Char('\u{e9}')]);
    assert_eq!(read(b"\x1b[<0;3;2M\x1b[<0;3;2m\x1b[<65;1;1M"), [Key::Click(2, 1), Key::WheelDown(0, 0)]);
    assert_eq!(read(b"\x1b[3~\x1b[5~\x1b[6~"), [Key::Delete, Key::PageUp, Key::PageDown]);
}

#[test]
fn what_is_pasted_is_no_key_however_it_comes() {
    let pasted = |text: &str| text.chars().map(Key::Pasted).collect::<Vec<_>>();
    let mut keys = Keys::default();
    assert_eq!(
        keys.read(b"a\x1b[200~dy\r\n\x1b[Aq\x1b[201~b"),
        [vec![Key::Char('a')], pasted("dy[Aq"), vec![Key::Char('b')]].concat()
    );
    // Cut anywhere, as a slow line cuts it, and longer than any key.
    let long = "dy".repeat(2000);
    let sent = format!("\x1b[200~{long}\x1b[201~");
    let seen: Vec<Key> = sent.as_bytes().chunks(3).flat_map(|part| keys.read(part)).collect();
    assert!(seen.iter().all(|key| matches!(key, Key::Pasted(_))) && seen.len() == 1600, "{}", seen.len());
    assert_eq!(keys.read(b"q"), [Key::Char('q')]);
}

#[test]
fn what_never_ends_is_dropped() {
    for start in [&b"\x1b[1"[..], b"\x1b]"] {
        let mut keys = Keys::default();
        keys.read(start);
        for _ in 0..200 {
            keys.read(b"1;1;1;1;");
        }
        assert!(keys.held <= Keys::LONGEST);
        let mut seen = keys.read(b"\x07");
        seen.extend(keys.read(b"q"));
        assert_eq!(seen.last(), Some(&Key::Char('q')));
    }
}

#[test]
fn escapes_without_end_are_not_all_held() {
    let mut keys = Keys::default();
    keys.read(b"\x1b]");
    keys.read(&[0x1b; 100]);
    assert!(keys.held >= 102, "nothing came of them: {} are counted", keys.held);
    for _ in 0..200 {
        keys.read(&[0x1b; 16]);
        assert!(keys.held <= Keys::LONGEST, "{}", keys.held);
    }
}

#[test]
fn what_no_key_sends_is_nothing_and_what_comes_after_is_read() {
    let mut keys = Keys::default();
    assert_eq!(keys.read(b"\x1b[200;9;9Z\xff\xfe").iter().filter(|key| **key == Key::Stop).count(), 0);
    assert_eq!(keys.read(b"q").last(), Some(&Key::Char('q')));
}
