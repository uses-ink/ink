//! What the log of a server says, and how.

#[path = "log/sought.rs"]
mod sought;

use std::io::{BufRead as _, Read as _, Write as _};
use std::process::Stdio;

use serde_json::Value;

use crate::place::Place;
use crate::running::Running;
use crate::server;

/// What `wren` sends, which no log may hold.
const SECRET: &str = "Between us.";

fn send(place: &Place, running: &Running) {
    send_as(place, running, SECRET);
}

fn send_as(place: &Place, running: &Running, text: &str) {
    let mut sent = place.send(running, "hi.md");
    writeln!(sent.stdin.take().unwrap(), "{text}").unwrap();
    assert!(sent.wait().unwrap().success());
}

#[test]
fn under_systemd_journald_is_told_how_bad_each_line_is_and_not_the_time() {
    let place = Place::new();
    let (said, stderr) = std::io::pipe().unwrap();
    let own = rustix::fs::fstat(&stderr).unwrap();
    let words = [&Running::WORDS[..], &["--build.confine=none"]].concat();
    let mut child = server(&place.0, &words)
        .env("JOURNAL_STREAM", format!("{}:{}", own.st_dev, own.st_ino))
        .stderr(stderr)
        .spawn()
        .unwrap();
    let said = std::io::BufReader::new(said).lines().map(Result::unwrap);
    let mut said = said.filter(|line| line.contains("every file") || line.contains("ink is up"));
    assert!(said.next().unwrap().starts_with("<4> WARN builds can reach"));
    assert!(said.next().unwrap().starts_with("<6> INFO ink is up"));
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn under_systemd_why_the_server_does_not_start_is_an_error_in_the_journal() {
    let place = Place::new();
    std::fs::create_dir_all(place.at("ink")).unwrap();
    std::fs::write(place.at("ink/layout"), r#"{"layout":7}"#).unwrap();
    let (said, stderr) = std::io::pipe().unwrap();
    let own = rustix::fs::fstat(&stderr).unwrap();
    let mut child = server(&place.0, &Running::WORDS)
        .env("JOURNAL_STREAM", format!("{}:{}", own.st_dev, own.st_ino))
        .stderr(stderr)
        .spawn()
        .unwrap();
    assert!(!child.wait().unwrap().success());
    let said: Vec<_> = std::io::BufReader::new(said).lines().map(Result::unwrap).collect();
    assert!(said.iter().any(|line| line.contains("server.newer")), "{said:?}");
    assert!(said.iter().all(|line| line.starts_with("<3>")), "{said:?}");
}

#[test]
fn at_the_usual_level_no_reader_and_nothing_of_a_file_is_in_the_log() {
    let place = Place::new();
    let mut running = place.start();
    send(&place, &running);
    let mut web = std::net::TcpStream::connect(running.at("http")).unwrap();
    web.write_all(b"GET /docs/ HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
    std::io::copy(&mut web, &mut std::io::sink()).unwrap();
    let said = running.rest();
    assert!(said.iter().any(|line| line.contains("answered")), "{said:?}");
    assert!(!said.iter().any(|line| line.contains(SECRET) || line.contains("/docs/")), "{said:?}");
}

#[test]
fn a_line_about_a_connection_has_its_number_however_little_is_logged() {
    let place = Place::new();
    let mut server = server(&place.0, &[&Running::WORDS[..], &["--build.program", "gated"]].concat());
    // The addresses it listens on are told at a lower level than the rest is.
    server.env("INK_LOG", "warn,ink_server::command=info");
    let mut running = Running::of(server);
    // Only now: the server has tried it at its start.
    std::fs::write(place.at("gated"), "#!/bin/sh\nkill -9 $$\n").unwrap();
    let mut sent = place.send(&running, "hi.md");
    writeln!(sent.stdin.take().unwrap(), "hi").unwrap();
    assert!(!sent.wait().unwrap().success());
    let crashed = running.hear("a build crashed");
    assert!(crashed.contains("visit{id=1 "), "{crashed}");
}

#[test]
fn a_program_that_only_inherits_the_variable_writes_plain_lines() {
    let place = Place::new();
    let mut child =
        server(&place.0, &Running::WORDS).env("JOURNAL_STREAM", "1:2").stderr(Stdio::piped()).spawn().unwrap();
    let first = std::io::BufReader::new(child.stderr.take().unwrap()).lines().next().unwrap().unwrap();
    assert!(!first.starts_with('<'), "{first}");
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn what_was_sent_and_the_build_of_it_are_one_visit() {
    let place = Place::new();
    // A page with a card is built once more when that is drawn, before the second visit or after it.
    let mut running = place.told(&["--log.form", "json", "--build.cards=false"]);
    for id in [1, 2] {
        send(&place, &running);
        // The one before may have been built again since, with its card.
        let built = loop {
            let built = running.hear("\"built\"");
            if id == 1 || !built.contains("\"id\":1") {
                break built;
            }
        };
        let answered = running.hear("\"answered\"");
        for line in [&built, &answered] {
            assert!(!line.contains(SECRET), "{line}");
            let line: Value = serde_json::from_str(line).unwrap();
            assert_eq!((&line["spans"][0]["id"], &line["handle"]), (&id.into(), &"wren".into()), "{line}");
            assert!(line["took_ms"].is_u64(), "{line}");
        }
        assert!(built.contains("\"live\":true"), "{built}");
        assert!(answered.contains("\"what\":\"pipe\"") && answered.contains("\"end\":\"done\""), "{answered}");
    }
}

#[test]
fn a_reader_is_logged_only_when_asked_for_and_never_with_what_nobody_else_may_know() {
    let place = Place::new();
    let words = [&Running::WORDS[..], &["--log.form", "plain"]].concat();
    let mut child = server(&place.0, &words).env("INK_LOG", "ink_server=debug").stderr(Stdio::piped()).spawn().unwrap();
    let mut said = std::io::BufReader::new(child.stderr.take().unwrap()).lines().map(Result::unwrap);
    let up = said.find(|line| line.contains("ink is up")).unwrap();
    let at = up.split_once("http=").unwrap().1.split_whitespace().next().unwrap();
    let mut read = |path: &str| {
        let mut web = std::net::TcpStream::connect(at).unwrap();
        write!(web, "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
        said.find(|line| line.contains("read method=GET")).unwrap()
    };
    let docs = read("/docs/?token=secret");
    assert!(docs.contains("/docs/") && docs.contains("status=200") && !docs.contains("secret"), "{docs}");
    // The address of a draft, however it is spelled.
    for path in ["/drafts/secret/", "/drafts/secret", "/%64rafts/secret/", "/drafts//secret/", "/drafts/%zz/secret/"] {
        let draft = read(path);
        assert!(draft.contains("status=404") && !draft.contains("secret"), "{draft}");
    }
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn a_builder_that_waits_is_not_given_the_folder_an_undo_put_in_place_of_its_own() {
    let place = Place::new();
    let mut running = Running::start(&place.0, &[]);
    send(&place, &running);
    send_as(&place, &running, "Another.");
    let mut undone = place.send(&running, "undo");
    drop(undone.stdin.take());
    assert!(undone.wait().unwrap().success());
    let said = running.rest();
    assert!(!said.iter().any(|line| line.contains("a build failed")), "{said:?}");
}

#[test]
fn the_address_of_a_draft_that_is_read_is_in_no_line_of_the_log() {
    let place = Place::new();
    let words = [&Running::WORDS[..], &["--log.form", "plain"]].concat();
    let mut serving = server(&place.0, &words);
    serving.env("INK_LOG", "ink_server=debug");
    let mut running = Running::of(serving);
    let said = place.sent(&running, "plan.md", "---\ndraft: true\n---\n# Plan\n");
    let draft = said.split_whitespace().find_map(|word| word.split_once("/drafts/")).unwrap().1;
    // Its name alone, without what colours or ends a line.
    let key = &draft[..32];
    let mut web = std::net::TcpStream::connect(running.at("http")).unwrap();
    let asked = format!("GET /drafts/{key}/ HTTP/1.1\r\nHost: wren.localhost\r\nConnection: close\r\n\r\n");
    web.write_all(asked.as_bytes()).unwrap();
    let mut answer = String::new();
    web.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    let all = running.rest();
    assert!(all.iter().any(|line| line.contains("status=200")), "{all:?}");
    assert!(!all.iter().any(|line| line.contains(key)), "{all:?}");
}
