//! Writes the folder that every later server must start on: `tests/layout/<n>/`, one for each layout there has been.
//! It is made by this server as writers use it, with the clients of this machine, and never written by hand.

use std::fs;

use axum::http::{HeaderMap, HeaderValue, Method, header};
use camino::{Utf8Path, Utf8PathBuf};
use ink_server::Layout;
use jiff::Timestamp;

use crate::blog::{commit, made, push, taken, within};
use crate::pair::pair;
use crate::town::Town;

/// What a start makes again, and is not kept here. The server's own key is a secret, and a test brings one.
fn left_out(layout: &Layout) -> Vec<Utf8PathBuf> {
    let theirs = |who: &str| {
        let who = who.parse().unwrap();
        [layout.site(&who), layout.cache(&who), layout.places(&who).drafts]
    };
    let all = ["wren", "robin", "heron", "mira"].into_iter().flat_map(theirs);
    all.chain([layout.home(), layout.host_key()]).collect()
}

/// A folder with something of every kind a server keeps.
fn town() -> Town {
    // A clock at the start of time, so that a post dated ahead stays so.
    let town = within(Town::with(|host| host.worker.clock = || Timestamp::UNIX_EPOCH), &[]);
    let sent = |who: &str, name: &str, text: &str| {
        let done = town.ssh(who, &[name], text.as_bytes());
        assert!(done.ok(), "{who} {name}: {}{}", done.out, done.err);
    };
    taken(&push(&town, &["main"]));
    commit(&town, &[("notes/a.md", "# A note\n\nOne.\n")]);
    taken(&push(&town, &["main"]));
    made(&town, &["gc", "-q"]);
    sent("wren", "_ink.toml", "title = \"wren's\"\n");
    sent("wren", "1970-01-01-first.md", "# First\n\nThe first post.\n");
    sent("wren", "2999-01-01-later.md", "# Later\n\nNot yet.\n");
    sent("wren", "plan.md", "---\ndraft: true\n---\n# Plan\n\nA draft.\n");
    assert!(town.sftp("wren", "rename notes/a.md notes/b.md\n").ok());
    assert!(town.ssh("wren", &["undo"], b"").ok());

    let (_, let_in) = pair(&town, "laptop", |code| town.ssh("wren", &["keys", "add", code, "laptop"], b""));
    assert!(let_in.ok(), "{}{}", let_in.out, let_in.err);
    assert!(town.ssh("wren", &["keys", "name", "desk"], b"").ok());

    let invite = town.writers.invite(Some(&"wren".parse().unwrap()), &mut rand::rng()).unwrap();
    assert!(town.typed("robin", &format!("robin\r{invite}\r")).ok());
    sent("robin", "hi.md", "# Robin\n\nHello from robin.\n");
    town.writers.invite(None, &mut rand::rng()).unwrap();

    town.admit("heron", "heron");
    sent("heron", "hi.md", "Gone soon.\n");
    town.writers.close(&"heron".parse().unwrap()).unwrap();
    town.admit("mira", "mira");
    sent("mira", "hi.md", "Gone too.\n");
    assert!(town.ssh("mira", &["leave", "mira"], b"").ok());

    let headers = [(header::HOST, "wren.localhost"), (header::REFERER, "https://news.test/")];
    let headers = headers.map(|(name, value)| (name, HeaderValue::from_static(value)));
    let asked = town.web.answer(&Method::GET, HeaderMap::from_iter(headers), "/first/".parse().unwrap());
    assert!(town.runtime.block_on(asked).status().is_success());
    assert!(town.ssh("wren", &["stats"], b"").ok());
    town
}

fn copy(from: &Utf8Path, to: &Utf8Path, left_out: &[Utf8PathBuf]) {
    fs::create_dir_all(to).unwrap();
    for entry in from.read_dir_utf8().unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if left_out.iter().any(|left| entry.path() == left) {
            continue;
        }
        if entry.file_type().unwrap().is_dir() {
            copy(entry.path(), &to.join(name), left_out);
        } else {
            fs::copy(entry.path(), to.join(name)).unwrap();
        }
    }
}

#[test]
#[ignore = "writes tests/layout/<n>/: run it once, when the layout gets a new number"]
fn the_folder_of_this_layout_is_made() {
    let town = town();
    town.stop.cancel();
    let root = town.layout.root();
    let written = fs::read_to_string(root.join("layout")).unwrap();
    let number = serde_json::from_str::<serde_json::Value>(&written).unwrap()["layout"].as_u64().unwrap();
    let kept = Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/layout/{number}"));
    assert!(!kept.exists(), "{kept} is there: a folder of a layout that was is never made again");
    copy(root, &kept, &left_out(&town.layout));
}
