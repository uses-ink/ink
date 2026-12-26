//! The host's side of writers' domains.

use insta_cmd::assert_cmd_snapshot;

use crate::held::Held;
use crate::running::Running;
use crate::server;

#[test]
fn domains() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    let done = |words: &[&str]| server(&folder, words).output().unwrap();
    assert_eq!(done(&["domains"]).stderr, b"no domains yet. writers get them where domains.listen is set\n");
    assert!(done(&["domains", "block", "example.com"]).status.success());
    assert_cmd_snapshot!("domain-list", server(&folder, &["domains"]));
    assert!(done(&["domains", "unblock", "example.com"]).status.success());
    for words in [["domains", "unblock", "example.com"], ["domains", "remove", "blog.example.com"]] {
        let done = done(&words);
        assert!(!done.status.success() && String::from_utf8_lossy(&done.stderr).contains("server.domain"), "{done:?}");
    }
    let open = done(&[
        "run",
        "--domain",
        "http://localhost",
        "--ssh.listen",
        "127.0.0.1:0",
        "--http.listen",
        "127.0.0.1:0",
        "--domains.listen",
        "0.0.0.0:0",
    ]);
    assert!(!open.status.success() && String::from_utf8_lossy(&open.stderr).contains("server.loopback"), "{open:?}");
}

#[test]
fn a_block_that_cannot_take_the_name_yet_says_it_is_blocked_and_to_run_it_again() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    let other = Held::lock(folder.path().join("ink/domains.lock").to_str().unwrap());
    let block = || server(&folder, &["domains", "block", "example.com"]).output().unwrap();
    let done = block();
    let [said, why] = [&done.stdout, &done.stderr].map(|text| String::from_utf8_lossy(text));
    assert!(!done.status.success() && said.contains("example.com is blocked") && said.contains("again"), "{said}");
    assert!(why.contains("disk.changing"), "{why}");
    drop(other);
    assert!(block().status.success());
}

#[test]
fn the_lock_of_domains_in_the_root_is_nothing_check_or_a_start_minds() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    let done = |words: &[&str]| server(&folder, words).output().unwrap();
    assert!(done(&["domains", "block", "example.com"]).status.success());
    assert!(folder.path().join("ink/domains.lock").exists());
    Running::start(&folder, &[]).stop();
    let ports = ["--ssh.listen=127.0.0.1:0", "--http.listen=127.0.0.1:0", "--disk.spare=0"];
    let checked = done(&[&["check", "--offline", "--domain=http://localhost"][..], &ports].concat());
    let found = String::from_utf8_lossy(&checked.stdout);
    assert!(checked.status.success() && !found.contains("domains.lock"), "{found}");
}
