//! What a delete could not take off the disk goes when the sessions that wrote it end.

use std::io::{Read as _, Write as _};
use std::process::{Child, Command, Stdio};

use crate::soon::soon;
use crate::town::Town;

/// A town with one writer.
fn town() -> Town {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    town
}

/// What the host types to delete them, from beside the server.
fn delete(town: &Town) -> String {
    let (server, root) = (env!("CARGO_BIN_EXE_ink-server"), town.root());
    ["close", "delete"].map(|verb| format!("'{server}' writers {verb} wren --root '{root}/ink' >&2")).join(" && ")
}

fn shell(script: &str) {
    assert!(Command::new("sh").args(["-c", script]).status().unwrap().success());
}

/// Leaves what a session that still ran would have left.
fn plant(town: &Town) {
    std::fs::create_dir_all(town.temp.path().join("ink/scratch/.half-rest/a")).unwrap();
}

fn swept(town: &Town) {
    let rest = town.temp.path().join("ink/scratch/.half-rest");
    soon("what was left was not swept when the session ended", || !rest.exists());
}

/// A session that is open: its client, which waits to say more.
fn open(town: &Town, command: &str) -> Child {
    let mut client = town.client("ssh", "wren");
    client.args(["127.0.0.1", command]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    client.spawn().unwrap()
}

/// One that has sent a part of a file.
fn sending(town: &Town) -> Child {
    let mut client = open(town, "new.md");
    client.stdin.as_mut().unwrap().write_all(b"New.\n").unwrap();
    let uploads = town.temp.path().join("ink/scratch/writers/wren/uploads");
    soon("no upload began", || uploads.read_dir().is_ok_and(|mut all| all.next().is_some()));
    client
}

#[test]
fn what_a_deleted_writer_left_goes_when_their_pipe_ends() {
    let town = town();
    let mut client = sending(&town);
    shell(&delete(&town));
    plant(&town);
    drop(client.stdin.take());
    swept(&town);
    client.wait().unwrap();
}

#[test]
fn what_a_deleted_writer_left_goes_when_their_connection_breaks() {
    let town = town();
    let mut client = sending(&town);
    shell(&delete(&town));
    plant(&town);
    client.kill().unwrap();
    client.wait().unwrap();
    swept(&town);
}

#[test]
fn what_a_deleted_writer_left_goes_when_their_push_ends() {
    let town = town();
    let mut client = open(&town, "git-receive-pack '/'");
    // The server speaks first, once it has their folder.
    client.stdout.as_mut().unwrap().read_exact(&mut [0; 4]).unwrap();
    shell(&delete(&town));
    plant(&town);
    drop(client.stdin.take());
    swept(&town);
    client.wait().unwrap();
}

#[test]
fn what_a_deleted_writer_left_goes_when_their_sftp_ends() {
    let town = town();
    let rest = format!("mkdir -p '{}/ink/scratch/.half-rest/a'", town.root());
    town.sftp("wren", &format!("ls\n!{} && {rest}\n", delete(&town)));
    swept(&town);
}
