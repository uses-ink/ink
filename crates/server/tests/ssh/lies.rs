//! What a build that was taken over says and does, which it gets nothing by.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use tokio::time::Instant;

use crate::host::Host;
use crate::town::Town;

/// Puts a script in the place of `ink` whose builds always name another picture that waits, and so many as no folder holds.
/// It notes each build beside itself, and does `what` instead of shrinking one.
fn lying(at: &Path, host: &mut Host, what: &str) {
    let ink = &host.worker.program;
    let text = format!(
        r#"#!/bin/sh
[ "$1" = shrink ] && {{ echo x >> "$0.shrunk"; {what}; }}
'{ink}' "$@" | while IFS= read -r line; do
case "$line" in *'"wants":'*)
echo x >> "$0.built"
name=$(printf 'z%04d.png' "$(wc -l < "$0.built")")
line=$(printf '%s\n' "$line" | sed 's/"wants":{{"first":\[\],"pictures":0}}/"wants":{{"first":[{{"file":"'"$name"'","cost":1,"card":null,"smaller":true,"mailed":false}}],"pictures":9999999}}/') ;;
esac
printf '%s\n' "$line"
done
"#
    );
    let script = at.join("ink");
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    host.worker.program = script.to_str().unwrap().into();
}

/// How often the script noted this.
fn noted(at: &Path, what: &str) -> usize {
    std::fs::read_to_string(at.join(what)).map_or(0, |text| text.lines().count())
}

#[test]
fn a_build_that_always_names_another_picture_is_not_asked_for_ever() {
    let temp = tempfile::tempdir().unwrap();
    let town = Town::with(|host| lying(temp.path(), host, "exit 0"));
    for file in 0..40 {
        town.put("wren", &format!("{file}.txt"), "Hi.\n");
    }
    let sent = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(sent.ok(), "{}", sent.err);
    assert_eq!((noted(temp.path(), "ink.shrunk"), noted(temp.path(), "ink.built")), (1, 2), "{}", sent.err);
    // Nor is it believed how many there are.
    assert!(sent.err.contains("41 pictures are still being made smaller"), "{}", sent.err);
}

#[test]
fn what_builds_name_has_a_site_built_no_more_often_than_its_writer_may() {
    let temp = tempfile::tempdir().unwrap();
    let mut town = Town::with(|host| {
        lying(temp.path(), host, "exit 0");
        host.share.pace = std::num::NonZeroU32::MIN;
    });
    let mut ssh = town.client("ssh", "wren");
    let mut ssh = ssh.args(["127.0.0.1", "hi.md"]).stdin(std::process::Stdio::piped()).spawn().unwrap();
    std::io::Write::write_all(&mut ssh.stdin.take().unwrap(), b"Hi.\n").unwrap();
    let start = Instant::now();
    while noted(temp.path(), "ink.shrunk") == 0 {
        assert!(start.elapsed() < Duration::from_secs(3), "nothing was built");
        std::thread::yield_now();
    }
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(noted(temp.path(), "ink.built"), 1, "the one build a minute was that of the upload");
    town.stop.cancel();
    town.runtime.block_on(town.served.take().unwrap()).unwrap();
    ssh.wait().unwrap();
}

#[test]
fn all_pictures_of_an_upload_have_one_time() {
    let temp = tempfile::tempdir().unwrap();
    let town = Town::with(|host| {
        lying(temp.path(), host, "exec sleep 9");
        host.worker.pictures = Duration::from_millis(300);
    });
    let start = Instant::now();
    let sent = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(sent.ok() && sent.err.contains("go on with what you send next"), "{}", sent.err);
    assert!(start.elapsed() < Duration::from_secs(3), "each had a time of its own");
    assert_eq!(noted(temp.path(), "ink.shrunk"), 1);
}

#[test]
fn one_that_works_on_once_it_is_done_is_ended() {
    let temp = tempfile::tempdir().unwrap();
    let script = temp.path().join("ink");
    let town = Town::with(|host| {
        // It answers by `ink`, through a pipe that it holds open itself, and then never waits for another order.
        let text = format!(
            "#!/bin/sh\nread -r line\nmkfifo \"$0.pipe\"\nexec 3<>\"$0.pipe\"\necho \"$line\" >&3\n\
             '{}' \"$@\" --once <&3\necho $$ > \"$0.id\"\nwhile :; do :; done\n",
            host.worker.program
        );
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        host.worker.program = script.to_str().unwrap().into();
        host.worker.time = Duration::from_secs(1);
    });
    let sent = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(sent.ok(), "{}", sent.err);
    let start = Instant::now();
    let there = || match std::fs::read_to_string(temp.path().join("ink.id")) {
        Ok(id) => id.trim().is_empty() || Path::new("/proc").join(id.trim()).exists(),
        Err(_) => true,
    };
    while there() {
        assert!(start.elapsed() < Duration::from_secs(4), "it is at work still, and nobody asked it to be");
        std::thread::sleep(Duration::from_millis(20));
    }
}
