//! What an editor or a build in CI reads: one line a finding, and an exit code that stops it.

use insta_cmd::assert_cmd_snapshot;

use crate::Place;

#[test]
fn a_finding_is_a_line_that_opens_its_place() {
    let place = Place::new();
    assert_cmd_snapshot!("check-short", place.ink(&["check", "notes", "--cache", "cache", "--short"]));
    std::fs::write(place.path().join("notes/_ink.toml"), "title = \n").unwrap();
    let done = place.ink(&["check", "notes", "--cache", "cache", "--short"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stdout);
    assert!(said.starts_with("notes/_ink.toml:1:9: error[site.settings]: _ink.toml does not parse: "), "{said}");
    assert!(done.status.code() == Some(1) && said.lines().count() == 1, "{said}");
    let done = place.ink(&["check", "notes", "--cache", "cache", "--json"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stdout);
    assert!(
        said.contains(r#"{"type":"failed","code":"site.settings","#) && said.contains(r#""bytes":[8,8]"#),
        "{said}"
    );
}

#[test]
fn strict_fails_on_a_warning_and_writes_no_site() {
    let place = Place::new();
    let build = ["build", "notes", "--address", "https://wren.uses.ink", "--cache", "cache", "--strict"];
    for words in [&["check", "notes", "--cache", "cache", "--strict"][..], &build] {
        let done = place.ink(words).output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.code() == Some(1) && said.contains("error[cli.strict]: 3 warnings"), "{said}");
    }
    for words in
        [&["check", "notes", "--cache", "cache", "--strict", "--json"][..], &[&build[..], &["--json"]].concat()]
    {
        let said = place.ink(words).output().unwrap().stdout;
        let said = String::from_utf8_lossy(&said);
        assert!(said.lines().last().is_some_and(|line| line.contains(r#""code":"cli.strict""#)), "{said}");
    }
    assert!(!place.path().join("public").exists(), "nothing is written over a warning");
    for name in ["2026-12-18-canal.md", "gears.md", "deck.docx"] {
        std::fs::remove_file(place.path().join("notes").join(name)).unwrap();
    }
    let done = place.ink(&build).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    assert!(place.path().join("public/index.html").is_file());
}

#[test]
fn a_time_that_is_none_is_answered_with_how_one_is_written() {
    let done = Place::new().ink(&["check", "notes", "--now", "2027-01-01"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.code() == Some(2) && said.contains("written like 2027-01-01T00:00Z"), "{said}");
}
