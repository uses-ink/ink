//! What the host does to a writer, and undoes.

use std::time::Duration;

use axum::http::header::{ETAG, IF_NONE_MATCH};
use axum::http::{HeaderValue, StatusCode};
use ink_server::Return;
use jiff::Timestamp;
use model::Handle;
use russh::ChannelMsg;

use crate::caller::{hung_up, wren as connected};
use crate::soon::soon;
use crate::town::Town;

fn wren() -> Handle {
    "wren".parse().unwrap()
}

#[test]
fn a_build_does_not_bring_a_closed_site_back() {
    let temp = tempfile::tempdir().unwrap();
    let script = temp.path().join("ink");
    let town = Town::with(|host| {
        // The host closes them once their build has begun.
        let (server, ink) = (env!("CARGO_BIN_EXE_ink-server"), &host.worker.program);
        let text = format!("#!/bin/sh\n'{server}' writers close wren --root . >&2\nexec '{ink}' \"$@\"\n");
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
        host.worker.program = script.to_str().unwrap().into();
    });
    let done = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(!done.ok() && done.err.contains("this site is closed"), "{}{}", done.out, done.err);
    assert!(!town.has("wren", "/hi/"));
}

#[test]
fn one_who_is_closed_has_no_site_and_no_way_in_until_they_are_let_back() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let ask = |known: Option<&HeaderValue>| {
        let mut headers = axum::http::HeaderMap::new();
        headers.insert("host", "wren.localhost".parse().unwrap());
        headers.extend(known.map(|tag| (IF_NONE_MATCH, tag.clone())));
        let answer = town.web.answer(&axum::http::Method::GET, headers, "/hi/".parse().unwrap());
        town.runtime.block_on(answer)
    };
    let seen = ask(None).headers()[ETAG].clone();
    assert_eq!(ask(Some(&seen)).status(), StatusCode::NOT_MODIFIED);
    town.writers.close(&wren()).unwrap();
    // Ink's own page would say that nobody is there, and this server has none.
    assert_eq!(ask(Some(&seen)).status(), StatusCode::SERVICE_UNAVAILABLE, "not even to one who has read it");
    assert!(!town.ssh("wren", &["hi.md"], b"Again.\n").ok());
    assert!(!town.typed("wren", "wren\r\x03").ok());
    assert_eq!(town.sent("wren"), ["hi.md"], "what they sent stays");

    assert_eq!(town.writers.reopen(&wren(), Timestamp::MIN).unwrap(), Return::Back, "they have their key still");
    soon("it did not come back", || town.has("wren", "/hi/"));
    assert!(town.ssh("wren", &["hi.md"], b"Again.\n").ok());
}

#[test]
fn one_the_host_deletes_can_start_anew_on_a_server_that_runs() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    assert!(town.writers.delete(&wren()).is_err(), "not before they are closed");
    town.writers.close(&wren()).unwrap();
    town.writers.delete(&wren()).unwrap();
    assert!(!town.ssh("wren", &["hi.md"], b"Again.\n").ok());
    assert_eq!(town.writers.reopen(&wren(), Timestamp::MIN).unwrap(), Return::Keyless);
    town.admit("wren", "wren");
    assert!(town.ssh("wren", &["new.md"], b"New.\n").ok());
    assert_eq!(town.sent("wren"), ["new.md"]);
    assert!(town.has("wren", "/new/") && !town.has("wren", "/hi/"));
}

#[test]
fn a_session_that_was_open_sends_nothing_more() {
    let town = Town::new();
    town.write("hi.md", "Hi.\n");
    let close = format!("!'{}' writers close wren --root '{}/ink'", env!("CARGO_BIN_EXE_ink-server"), town.root());
    let done = town.sftp("wren", &format!("put hi.md\n{close}\n-put hi.md second.md\n-rename hi.md third.md\n"));
    assert_eq!(town.sent("wren"), ["hi.md"], "{}{}", done.out, done.err);
    assert!(!town.has("wren", "/hi/"));
}

#[test]
fn a_file_on_its_way_when_they_are_closed_is_not_kept() {
    let town = Town::with(|host| host.pace.greeting = Duration::from_millis(700));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    town.runtime.block_on(async {
        let caller = connected(&town).await;
        let mut pipe = caller.channel_open_session().await.unwrap();
        pipe.exec(true, "half.md").await.unwrap();
        assert!(matches!(pipe.wait().await, Some(ChannelMsg::Success)));
        pipe.data_bytes(&b"half a file"[..]).await.unwrap();
        town.writers.close(&wren()).unwrap();
        hung_up(caller).await;
    });
    assert_eq!(town.sent("wren"), ["hi.md"]);
}

#[test]
fn builds_of_a_folder_that_was_replaced_and_of_the_new_one_do_not_overlap() {
    let temp = tempfile::tempdir().unwrap();
    let (script, held) = (temp.path().join("ink"), temp.path().join("held"));
    assert!(std::process::Command::new("mkfifo").arg(&held).status().unwrap().success());
    let town = Town::with(|host| {
        // The host puts another folder in place of theirs while the first build runs.
        let text = format!(
            "#!/bin/sh\nif mkdir '{0}.once' 2>/dev/null; then\nmv writers/wren/folder '{0}.old' && mkdir writers/wren/folder\ncat '{0}' >&2\nelse : > '{0}.second'\nfi\n\
             exec '{1}' \"$@\"\n",
            held.display(),
            host.worker.program
        );
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
        host.worker.program = script.to_str().unwrap().into();
        host.share.builds = 2.try_into().unwrap();
    });
    std::thread::scope(|scope| {
        let first = scope.spawn(|| town.ssh("wren", &["hi.md"], b"Hi.\n").err);
        // Opened once the first build is held there.
        let go = std::fs::File::options().write(true).open(&held).unwrap();
        let second = scope.spawn(|| town.ssh("wren", &["new.md"], b"New.\n"));
        soon("nothing came in", || !town.sent("wren").is_empty());
        // Many times what a build takes to start, were nothing holding it.
        std::thread::sleep(Duration::from_millis(200));
        assert!(!temp.path().join("held.second").exists(), "two builds of one writer run at once");
        drop(go);
        first.join().unwrap();
        let second = second.join().unwrap();
        assert!(second.ok(), "{}{}", second.out, second.err);
    });
    assert!(town.has("wren", "/new/"));
}

#[test]
fn nothing_is_written_where_a_link_in_place_of_a_folder_leads() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let (folder, elsewhere) = (town.layout.folder(&wren()), town.temp.path().join("elsewhere"));
    std::fs::rename(&folder, &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &folder).unwrap();
    assert!(!town.ssh("wren", &["new.md"], b"New.\n").ok());
    let there: Vec<_> = std::fs::read_dir(&elsewhere).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(there, ["hi.md"]);
}
