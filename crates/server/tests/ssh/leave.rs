//! How a writer leaves.

use std::os::unix::fs::PermissionsExt as _;

use russh::ChannelMsg;

use crate::caller::{call, key};
use crate::town::Town;

/// All there is under the server's own folder with the name `who`, or right in a folder with that name.
fn traces(town: &Town, who: &str) -> Vec<String> {
    let root = town.layout.root();
    let (mut found, mut left) = (Vec::new(), vec![root.to_owned()]);
    while let Some(folder) = left.pop() {
        for entry in folder.read_dir_utf8().unwrap() {
            let path = entry.unwrap().into_path();
            if path.file_name() == Some(who) || folder.file_name() == Some(who) {
                found.push(path.strip_prefix(root).unwrap().to_string());
            }
            if path.is_dir() && folder.file_name() != Some(who) {
                left.push(path);
            }
        }
    }
    found.retain(|path| path != &format!("writers/{who}"));
    found.sort();
    found
}

#[test]
fn one_who_leaves_takes_everything_but_the_name() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    town.write("repo/hi.md", "Hi.\n");
    for words in
        [&["init", "-q"][..], &["add", "."], &["commit", "-qm", "hi"], &["push", "-q", "ssh://127.0.0.1/", "main"]]
    {
        let done = town.git("repo", words);
        assert!(done.ok(), "{words:?}: {}", done.err);
    }
    assert!(traces(&town, "wren").len() > 4, "there is something to delete");

    let asked = town.ssh("wren", &["leave"], b"");
    assert!(
        asked.ok() && asked.out.contains("leave wren") && asked.out.contains("scp -r localhost:/ ./copy"),
        "{}{}",
        asked.out,
        asked.err
    );
    let other = town.ssh("wren", &["leave", "mira"], b"");
    assert!(
        !other.ok() && other.err.contains("mira is not your name") && other.err.contains("leave wren"),
        "{}",
        other.err
    );
    assert!(town.has("wren", "/hi/"), "neither did anything");

    let left = town.ssh("wren", &["leave", "wren"], b"");
    assert!(left.ok() && left.out.contains("bye"), "{}{}", left.out, left.err);
    assert_eq!(traces(&town, "wren"), ["writers/wren/who"]);
    assert!(!town.ssh("wren", &["hi.md"], b"Again.\n").ok(), "the key is no one's");
    let wren = "wren".parse().unwrap();
    assert!(town.writers.free(&wren).is_err(), "and the name goes to nobody");

    town.writers.reopen(&wren, jiff::Timestamp::MIN).unwrap();
    town.admit("wren", "wren");
    assert!(town.ssh("wren", &["new.md"], b"New.\n").ok(), "unless the host gives it back");
    assert!(town.has("wren", "/new/") && !town.has("wren", "/hi/"));
}

#[test]
fn a_name_that_is_no_text_shuts_its_writer_out_of_nothing() {
    use std::os::unix::ffi::OsStrExt as _;

    let town = Town::new();
    town.put("wren", "hi.md", "Hi.\n");
    let odd = std::ffi::OsStr::from_bytes(b"\xff.md");
    let wren = "wren".parse().unwrap();
    for folder in [town.layout.folder(&wren), town.layout.writer(&wren)] {
        std::fs::write(folder.as_std_path().join(odd), "The host's.").unwrap();
    }
    for (words, sent) in [(&["new.md"][..], &b"New.\n"[..]), (&[], b""), (&["undo"], b""), (&["history"], b"")] {
        let done = town.ssh("wren", words, sent);
        assert!(done.ok(), "{words:?}: {}{}", done.out, done.err);
    }
    assert!(town.has("wren", "/hi/") && !town.has("wren", "/new/"));
    assert!(town.layout.folder(&wren).as_std_path().join(odd).exists());
    assert!(town.ssh("wren", &["leave", "wren"], b"").ok());
    assert!(!town.layout.folder(&wren).exists());
    // This one is not in what they sent: ink does not know it, and says so.
    let left = town.layout.writer(&wren).as_std_path().join(odd);
    assert_eq!(town.layout.others(&wren).unwrap().len(), 1);
    std::fs::remove_file(left).unwrap();
}

#[test]
fn a_connection_that_was_open_brings_nothing_back() {
    let town = Town::new();
    town.runtime.block_on(async {
        let mut open = call(&town).await;
        assert!(open.authenticate_publickey("wren", key("wren")).await.unwrap().success());
        let mut other = call(&town).await;
        assert!(other.authenticate_publickey("wren", key("wren")).await.unwrap().success());
        for (caller, command) in [(&open, "leave wren"), (&other, "late.md"), (&other, "git-receive-pack /")] {
            // The server may have hung up on a key that is no one's by then.
            let Ok(mut channel) = caller.channel_open_session().await else { return };
            let said = async {
                channel.exec(true, command).await?;
                channel.data_bytes(&b"late"[..]).await?;
                channel.eof().await
            };
            let _ = said.await;
            while !matches!(channel.wait().await, None | Some(ChannelMsg::Close)) {}
        }
    });
    assert_eq!(traces(&town, "wren"), ["writers/wren/who"]);
}

#[test]
fn one_who_could_not_be_deleted_whole_can_ask_again() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    // Nothing goes from a folder that may not be written to, and this one is not theirs.
    let made = town.layout.made(&"wren".parse().unwrap());
    let stuck = made.parent().unwrap();
    let may = |mode| std::fs::set_permissions(stuck, std::fs::Permissions::from_mode(mode)).unwrap();
    may(0o500);
    let left = town.ssh("wren", &["leave", "wren"], b"");
    may(0o700);
    assert!(!left.ok() && left.err.contains("try again"), "{}{}", left.out, left.err);
    let again = town.ssh("wren", &["leave", "wren"], b"");
    assert!(again.ok() && again.out.contains("bye"), "{}{}", again.out, again.err);
    assert_eq!(traces(&town, "wren"), ["writers/wren/who"]);
}
