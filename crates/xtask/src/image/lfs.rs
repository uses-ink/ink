use std::io::Result;
use std::net::SocketAddr;
use std::path::Path;
use std::process::Command;

use super::Container;

/// The advice a writer with Git LFS gets, followed to the letter with the real client.
pub struct Lfs<'a> {
    /// The computer of a writer.
    pub image: &'a str,
    pub key: &'a Path,
    /// Where the server takes what writers send.
    pub ssh: SocketAddr,
}

impl Lfs<'_> {
    const SCRIPT: &'static str = include_str!("push.sh");

    pub fn attempt(&self) -> Result<()> {
        let mut podman = Command::new("podman");
        podman.args(["run", "--rm", "-i", "--network", "host", "--security-opt", "label=disable"]);
        podman.arg("-v").arg(format!("{}:/key:ro", self.key.display()));
        podman.arg("-e").arg(format!("PORT={}", self.ssh.port()));
        Container::told(podman.args([self.image, "sh"]), Self::SCRIPT.as_bytes()).map(drop)
    }
}
