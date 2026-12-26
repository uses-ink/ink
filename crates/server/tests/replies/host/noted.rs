use std::os::unix::fs::PermissionsExt as _;

use jiff::Timestamp;

use crate::held::Held;
use crate::{KEY, server};

/// A server's folder with nobody in it.
fn root() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("wren.pub"), KEY).unwrap();
    folder
}

/// What a command said, and whether it ended well.
fn said(folder: &tempfile::TempDir, words: &[&str]) -> (String, bool) {
    let done = server(folder, words).output().unwrap();
    (String::from_utf8(done.stdout).unwrap() + &String::from_utf8_lossy(&done.stderr), done.status.success())
}

/// The log without its times, each of which has to read as one.
fn log(folder: &tempfile::TempDir) -> Vec<String> {
    let text = std::fs::read_to_string(folder.path().join("ink/host.log")).unwrap_or_default();
    let lines = text.lines().map(|line| line.split_once(' ').unwrap());
    lines.map(|(time, deed)| time.parse::<Timestamp>().map(|_| deed.to_owned()).unwrap()).collect()
}

#[test]
fn what_a_host_does_is_noted_with_the_time_and_no_secret() {
    let folder = root();
    let invite = server(&folder, &["invites", "add"]).output().unwrap();
    let invite = String::from_utf8(invite.stdout).unwrap().trim().to_owned();
    let print = said(&folder, &["keys", "add", "wren", "wren.pub"]).0.split(' ').next().unwrap().to_owned();
    for words in [
        &["invites", "remove", &invite][..],
        &["writers", "close", "wren"],
        &["writers", "export", "wren"],
        &["writers", "reopen", "wren"],
        &["writers", "room", "wren", "1GiB"],
        &["writers", "room", "wren"],
        &["keys", "remove", &print],
        &["domains", "block", "example.net"],
        &["domains", "unblock", "example.net"],
        &["writers", "close", "wren"],
        &["writers", "delete", "wren"],
    ] {
        let (said, ended) = said(&folder, words);
        assert!(ended, "{words:?}: {said}");
    }
    let expected = [
        "made an invite".to_owned(),
        format!("added the key {print} to wren"),
        "took an invite back".to_owned(),
        "closed wren".to_owned(),
        "began to export wren".to_owned(),
        "exported wren".to_owned(),
        "reopened wren".to_owned(),
        "gave wren 1 GiB of room".to_owned(),
        "gave wren the room everyone has".to_owned(),
        format!("removed the key {print} from wren"),
        "blocked example.net".to_owned(),
        "unblocked example.net".to_owned(),
        "closed wren".to_owned(),
        "deleted wren".to_owned(),
    ];
    assert_eq!(log(&folder), expected);
    let text = std::fs::read_to_string(folder.path().join("ink/host.log")).unwrap();
    // The longest of the usual lines, which docs/host/care tells a year of them by.
    assert_eq!(text.lines().nth(1).unwrap().len(), 93, "{text}");
    let key = KEY.split(' ').nth(1).unwrap();
    assert!(!text.contains(&invite) && !text.contains(key), "{text}");
    let mode = std::fs::metadata(folder.path().join("ink/host.log")).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn what_did_nothing_is_not_noted() {
    let folder = root();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    for words in [
        &["writers", "reopen", "wren"][..],
        &["writers", "close", "robin"],
        &["writers", "delete", "wren"],
        &["domains", "remove", "example.net"],
        &["domains", "unblock", "example.net"],
    ] {
        said(&folder, words);
    }
    assert_eq!(log(&folder).len(), 1, "{:?}", log(&folder));
}

#[test]
fn a_log_that_cannot_be_written_is_said_after_what_was_done() {
    let folder = root();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    std::fs::remove_file(folder.path().join("ink/host.log")).unwrap();
    std::fs::create_dir(folder.path().join("ink/host.log")).unwrap();
    let (heard, ended) = said(&folder, &["writers", "close", "wren"]);
    assert!(!ended && heard.contains("wren is closed") && heard.contains("host.log"), "{heard}");
    assert!(heard.contains("server.unnoted") && heard.contains("it is done, and only the log lacks it"), "{heard}");
    // Nothing leaves that is not noted.
    let done = server(&folder, &["writers", "export", "wren"]).output().unwrap();
    assert!(!done.status.success() && done.stdout.is_empty(), "{done:?}");
    assert!(String::from_utf8_lossy(&done.stderr).contains("server.keep"), "{done:?}");
}

#[test]
fn an_export_that_stops_halfway_is_noted_as_that() {
    let folder = root();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    let full = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
    assert!(!server(&folder, &["writers", "export", "wren"]).stdout(full).status().unwrap().success());
    assert_eq!(log(&folder)[1..], ["began to export wren", "stopped halfway through exporting wren"]);
}

#[test]
fn a_delete_that_stops_halfway_is_noted_as_that() {
    let folder = root();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    assert!(said(&folder, &["writers", "close", "wren"]).1);
    // Their keys cannot be looked through, after their files are gone.
    let keys = folder.path().join("ink/keys");
    std::fs::remove_dir_all(&keys).unwrap();
    std::fs::write(&keys, "no folder").unwrap();
    assert!(!said(&folder, &["writers", "delete", "wren"]).1);
    assert_eq!(log(&folder).last().unwrap(), "stopped halfway through deleting wren");
}

#[test]
fn a_line_that_was_cut_off_does_not_run_into_the_next() {
    let folder = root();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    let path = folder.path().join("ink/host.log");
    std::fs::write(&path, "2026-12-26T12:00:00Z clo").unwrap();
    assert!(said(&folder, &["writers", "close", "wren"]).1);
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "2026-12-26T12:00:00Z clo");
    assert!(lines.len() == 2 && lines[1].ends_with(" closed wren"), "{text}");
}

#[test]
fn a_name_taken_from_a_writer_is_noted_with_whose_it_was_and_a_block_that_holds_halfway_too() {
    let folder = root();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    let has = || {
        let tie = r#"{"name":"blog.wren.test","state":"live","since":"2026-12-26T12:00:00Z","wrong":null,"found":null,"twin":false}"#;
        let book = format!(r#"{{"tie":{tie},"next":null,"served":[]}}"#);
        std::fs::write(folder.path().join("ink/writers/wren/domain"), book).unwrap();
    };
    has();
    assert!(said(&folder, &["domains", "remove", "blog.wren.test"]).1);
    has();
    assert!(said(&folder, &["domains", "block", "wren.test"]).1);
    let other = Held::lock(folder.path().join("ink/domains.lock").to_str().unwrap());
    assert!(!said(&folder, &["domains", "block", "example.net"]).1);
    drop(other);
    let expected = [
        "took from wren what they had at blog.wren.test",
        "blocked wren.test",
        "took from wren what they had at wren.test",
        "blocked example.net",
    ];
    assert_eq!(log(&folder)[1..], expected);
}
