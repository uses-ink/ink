//! Settings, from a file, the environment and flags.

use std::io::BufRead as _;
use std::process::{Command, Stdio};

use insta_cmd::assert_cmd_snapshot;

use crate::server;

#[test]
fn a_limit_that_would_stop_everything_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    for limit in
        ["--machine.builds", "--build.threads", "--build.memory", "--ssh.greeting", "--ssh.idle", "--upload.push"]
    {
        for none in ["0", "0s"] {
            let done = server(&folder, &["run", "--domain", "http://localhost", limit, none]).output().unwrap();
            let said = String::from_utf8_lossy(&done.stderr);
            assert!(done.status.code() == Some(2) && said.contains(limit), "{limit}: {said}");
        }
    }
}

#[test]
fn every_command_reads_the_file_and_the_variables() {
    let folder = tempfile::tempdir().unwrap();
    for name in ["file", "variable", "flag"] {
        std::fs::create_dir(folder.path().join(name)).unwrap();
        let mut add = server(&folder, &["invites", "add", "--root", name]);
        assert!(add.status().unwrap().success());
    }
    std::fs::write(folder.path().join("ink.toml"), "root = 'file'\n[ssh]\nidle = 5\n").unwrap();
    let told = ["invites", "--config", "ink.toml"];
    assert_cmd_snapshot!("value", server(&folder, &told));
    std::fs::write(folder.path().join("ink.toml"), "root = 'file'\n").unwrap();
    let invites = |command: &mut Command| {
        let done = command.output().unwrap();
        assert!(done.status.success(), "{done:?}");
        String::from_utf8(done.stdout).unwrap()
    };
    let known = ["file", "variable", "flag"].map(|root| invites(&mut server(&folder, &["invites", "--root", root])));
    let file = invites(server(&folder, &told).env_remove("INK_ROOT"));
    let variable = invites(server(&folder, &["invites"]).envs([("INK_CONFIG", "ink.toml"), ("INK_ROOT", "variable")]));
    let flag = invites(server(&folder, &["--root", "flag", "invites"]).envs([("INK_CONFIG", "ink.toml")]));
    assert_eq!([file, variable, flag], known);
    assert_cmd_snapshot!("gone", server(&folder, &["invites", "--config", "gone.toml"]));
    assert_cmd_snapshot!("variable", server(&folder, &["invites"]).env("INK_ROTO", "x"));
}

#[test]
fn a_variable_wins_over_the_file_in_a_section_and_for_a_choice() {
    let folder = tempfile::tempdir().unwrap();
    // An address that is no machine's own: with it, the server would not start.
    let file = "domain = 'http://localhost'\n[ssh]\nlisten = '192.0.2.1:1'\n[http]\nlisten = '127.0.0.1:0'\n[build]\nconfine = 'none'\n";
    std::fs::write(folder.path().join("ink.toml"), file).unwrap();
    let mut told = server(&folder, &["run"]);
    told.envs([("INK_CONFIG", "ink.toml"), ("INK_SSH_LISTEN", "127.0.0.1:0"), ("INK_BUILD_CONFINE", "full")]);
    let mut child = told.stderr(Stdio::piped()).spawn().unwrap();
    let said = std::io::BufReader::new(child.stderr.take().unwrap());
    let first = said.lines().map(Result::unwrap).find(|line| line.contains("every file") || line.contains("ink is up"));
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(first.unwrap().contains("ink is up"), "builds are confined");
}

#[test]
fn a_domain_no_writer_can_live_under_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let done = server(&folder, &["run", "--domain", "http://127.0.0.1"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.code() == Some(2) && said.contains("no name can go before it"), "{said}");
}
