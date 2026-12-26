//! The host's side of writers' domains.

use insta_cmd::assert_cmd_snapshot;

use crate::server;

#[test]
fn domains() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    let done = |words: &[&str]| server(&folder, words).output().unwrap();
    assert_eq!(done(&["domains"]).stderr, b"no domains yet\n");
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
