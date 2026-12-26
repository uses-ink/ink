use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use crate::running::Running;
use crate::server;
use crate::soon::soon;

/// A server's folder with one writer, wren, whose builds stop at a gate when there is one.
pub struct Place(pub tempfile::TempDir);

impl Place {
    pub fn new() -> Self {
        let place = Self(tempfile::tempdir().unwrap());
        let key =
            Command::new("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "", "-f"]).arg(place.at("wren")).status();
        assert!(key.unwrap().success());
        // As the server makes it.
        std::fs::create_dir(place.at("ink")).unwrap();
        assert!(server(&place.0, &["keys", "add", "wren", "wren.pub"]).status().unwrap().success());
        // A build runs in the server's folder, where the gate is. It opens it both ways, which waits for nobody: one that no test
        // reads would never end.
        let ink = env!("CARGO_BIN_EXE_ink-server");
        let gated =
            format!("#!/bin/sh\n[ -p gate ] && {{ exec 3<> gate; echo >&3; exec cat; }}\nexec '{ink}' \"$@\"\n");
        std::fs::write(place.at("gated"), gated).unwrap();
        std::fs::set_permissions(place.at("gated"), std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
        place
    }

    pub fn at(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }

    pub fn start(&self) -> Running {
        self.told(&[])
    }

    /// Starts one that is told more.
    pub fn told(&self, words: &[&str]) -> Running {
        // Each build is a program of its own then, and comes by the gate.
        Running::start(&self.0, &[&["--build.program", "gated", "--build.ready.time", "0s"], words].concat())
    }

    /// Starts to send a file, which ends once its stdin does.
    pub fn send(&self, running: &Running, name: &str) -> Child {
        let mut ssh = self.ssh(running, name);
        ssh.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap()
    }

    /// Sends `text` as the file `name`, and gives all that is said of it.
    pub fn sent(&self, running: &Running, name: &str, text: &str) -> String {
        let mut ssh = self.ssh(running, name);
        let mut child = ssh.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
        let said = child.wait_with_output().unwrap();
        assert!(said.status.success(), "{said:?}");
        [said.stdout, said.stderr].map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).concat()
    }

    fn ssh(&self, running: &Running, name: &str) -> Command {
        let at = running.at("ssh");
        let (host, port) = at.split_once(':').unwrap();
        let mut ssh = Command::new("ssh");
        ssh.args(["-F", "none", "-i"]).arg(self.at("wren")).args(["-p", port]).env_remove("SSH_AUTH_SOCK");
        for option in ["IdentitiesOnly=yes", "StrictHostKeyChecking=no", "UserKnownHostsFile=/dev/null"] {
            ssh.args(["-o", option]);
        }
        ssh.args([host, name]).stdin(Stdio::piped());
        ssh
    }

    /// Waits until all that was sent is safe on the disk, not only live.
    pub fn settled(&self) {
        soon("it is due still", || !self.at("ink/scratch/due/wren").exists());
    }

    pub fn page(&self) -> String {
        let folder = camino::Utf8PathBuf::from_path_buf(self.at("ink/scratch/builds/wren/site")).unwrap();
        let site = disk::Published::open(&folder, disk::Boot::now().as_ref()).unwrap().unwrap();
        String::from_utf8(site.read(&"/hi/".parse().unwrap()).unwrap()).unwrap()
    }
}
