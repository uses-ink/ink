use crate::server;

const WORDS: [&str; 6] = [
    "check",
    "--offline",
    "--domain=http://localhost",
    "--ssh.listen=127.0.0.1:0",
    "--http.listen=127.0.0.1:0",
    "--disk.spare=0",
];

/// The exit code and what is on stdout.
fn checked(folder: &tempfile::TempDir, more: &[&str]) -> (i32, String) {
    let done = server(folder, &[&WORDS[..], more].concat()).output().unwrap();
    (done.status.code().unwrap(), String::from_utf8(done.stdout).unwrap())
}

/// A backup that worked once, long ago: the one warning there is to give on a new folder.
fn stale(folder: &tempfile::TempDir) {
    let mark = std::fs::File::create(folder.path().join("done")).unwrap();
    mark.set_modified(std::time::SystemTime::UNIX_EPOCH).unwrap();
}

#[test]
fn a_warning_fails_check_only_when_it_is_strict() {
    let folder = tempfile::tempdir().unwrap();
    stale(&folder);
    let (code, said) = checked(&folder, &["--backup.mark=done"]);
    assert!(code == 0 && said.contains("warn"), "{said}");
    let (code, said) = checked(&folder, &["--backup.mark=done", "--strict"]);
    assert_eq!(code, 1, "{said}");
}

#[test]
fn what_the_host_chose_is_said_and_fails_nothing_even_strict() {
    let folder = tempfile::tempdir().unwrap();
    let (code, said) = checked(&folder, &["--backup.mark=done", "--build.confine=none", "--strict"]);
    assert_eq!(code, 0, "{said}");
    for subject in ["walls", "backup"] {
        assert!(said.lines().any(|line| line.starts_with("hint") && line.contains(subject)), "{subject}: {said}");
    }
    assert!(!said.contains("warn"), "{said}");
}

#[test]
fn check_says_its_findings_as_data() {
    let folder = tempfile::tempdir().unwrap();
    stale(&folder);
    let (code, said) = checked(&folder, &["--backup.mark=done", "--json", "--strict"]);
    assert_eq!(code, 1, "{said}");
    let said: serde_json::Value = serde_json::from_str(&said).unwrap();
    let found = said["found"].as_array().unwrap();
    let of = |subject: &str| found.iter().find(|one| one["subject"] == subject).unwrap();
    let backup = of("backup");
    assert_eq!((&backup["name"], &backup["verdict"]), (&"stale".into(), &"warn".into()), "{backup}");
    assert!(backup["fix"].as_str().unwrap().contains("ink-backup"), "{backup}");
    let dns = serde_json::json!({
        "subject": "dns", "name": "offline", "verdict": "unknown",
        "says": "not asked, nor the certificate: --offline", "fix": null, "ends": null
    });
    assert_eq!(of("dns"), &dns);
    assert_eq!(of("settings")["verdict"], "ok");
}

/// What stops `check` halfway leaves nothing for a program to read as all there is.
#[test]
fn a_check_that_cannot_finish_prints_no_json() {
    let folder = tempfile::tempdir().unwrap();
    let (code, said) = checked(&folder, &["--json", "--writer.folder=250"]);
    assert!(code > 1 && said.is_empty(), "{code}: {said}");
}
