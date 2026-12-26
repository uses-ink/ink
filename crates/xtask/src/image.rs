mod lfs;

use lfs::Lfs;
use std::io::{BufRead as _, BufReader, Error, Read as _, Result, Write as _};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};

use model::Size;

use crate::tool::Tool;

/// The image of the server, tried as a host would run it: under the limits containers have by themselves, and no others.
pub struct Image<'a> {
    root: &'a Path,
}

/// A container that runs, gone when it is let go.
struct Container(String);

impl<'a> Image<'a> {
    const FILE: &'static str = "deploy/Containerfile";
    /// More than one build needs, and less than any machine has: a server that asks the machine and not its container says so.
    const MEMORY: Size = Size(512 << 20);
    const PAGE: &'static str = "Out of a container.";

    pub fn of(root: &'a Path) -> Self {
        Self { root }
    }

    /// Makes the image, runs the tests of the walls in a container, and publishes a site to another.
    pub fn attempt(&self) -> Result<()> {
        let tests = self.build("tests")?;
        let server = self.build("server")?;
        let said = Container::run(Command::new("podman").args(["run", "--rm", "--network", "none", &tests]))?;
        if !said.contains("confine::") {
            return Err(Error::other(format!("no test of the walls ran:\n{said}")));
        }
        let writer = self.stage("deploy/box/Containerfile", "writer")?;
        Self::publish(&server, &writer)
    }

    /// Builds one stage with the crates that are on this machine, and says what it is called.
    fn build(&self, stage: &str) -> Result<String> {
        self.stage(Self::FILE, stage)
    }

    fn stage(&self, file: &str, stage: &str) -> Result<String> {
        let mut podman = Command::new("podman");
        podman.current_dir(self.root).args(["build", "--quiet", "--security-opt", "label=disable"]);
        let cargo = std::env::home_dir().unwrap_or_default().join(".cargo");
        for part in ["index", "cache"] {
            let here = cargo.join("registry").join(part);
            if here.is_dir() {
                podman.arg("-v").arg(format!("{}:/usr/local/cargo/registry/{part}:O", here.display()));
            }
        }
        podman.args(["--build-arg", "PROFILE=dev", "-f", file, "--target", stage, "."]);
        Ok(Container::run(&mut podman)?.trim().to_owned())
    }

    /// The memory a server says it shares among builds, without its tenths: `all=341.3 MiB`.
    fn split(said: &str) -> Option<Size> {
        let (_, all) = said.split_once("all=")?;
        let mut words = all.split_whitespace();
        let whole = words.next()?.split('.').next()?;
        format!("{whole}{}", words.next()?).parse().ok()
    }

    fn publish(image: &str, writer: &str) -> Result<()> {
        let keys = tempfile::tempdir()?;
        let key = keys.path().join("wren");
        Container::run(Command::new("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "", "-f"]).arg(&key))?;
        let ports = ["-p", "127.0.0.1::2222", "-p", "127.0.0.1::8080"];
        let mut podman = Command::new("podman");
        podman.args([
            "run",
            "--detach",
            "--rm",
            "--memory",
            &Self::MEMORY.0.to_string(),
            "-e",
            "INK_DOMAIN=http://localhost",
        ]);
        let server = Container(Container::run(podman.args(ports).arg(image))?.trim().to_owned());
        let said = server.up()?;
        if Self::split(&said).is_none_or(|all| all.0 >= Self::MEMORY.0) {
            return Err(Error::other(format!("it should share less than its container has:\n{said}")));
        }
        let mut add = Command::new("podman");
        add.args(["exec", "-i", &server.0, "ink-server", "keys", "add", "wren"]);
        Container::told(&mut add, &std::fs::read(key.with_extension("pub"))?)?;
        let ssh = server.port("2222")?;
        let mut send = Command::new("ssh");
        send.args(["-F", "none", "-p", &ssh.port().to_string(), "-i"]).arg(&key);
        for option in ["IdentitiesOnly=yes", "StrictHostKeyChecking=no", "UserKnownHostsFile=/dev/null"] {
            send.args(["-o", option]);
        }
        send.env_remove("SSH_AUTH_SOCK").args(["127.0.0.1", "hi.md"]);
        Container::told(&mut send, Self::PAGE.as_bytes())?;
        let mut page = String::new();
        let mut http = TcpStream::connect(server.port("8080")?)?;
        http.write_all(b"GET /hi/ HTTP/1.1\r\nHost: wren.localhost\r\nConnection: close\r\n\r\n")?;
        http.read_to_string(&mut page)?;
        if !page.contains(Self::PAGE) {
            return Err(Error::other(format!("the page is not there:\n{page}")));
        }
        Lfs { image: writer, key: &key, ssh }.attempt()
    }
}

impl Container {
    /// Waits until the server in it is up, and gives what it said until then.
    fn up(&self) -> Result<String> {
        let mut logs = Command::new("podman").args(["logs", "--follow", &self.0]).stderr(Stdio::piped()).spawn()?;
        let mut said = String::new();
        // One that does not start ends, and its log with it.
        for line in logs.stderr.take().into_iter().flat_map(|from| BufReader::new(from).lines()) {
            said = said + &line? + "\n";
            if said.contains("ink is up") {
                logs.kill()?;
                logs.wait()?;
                return Ok(said);
            }
        }
        logs.wait()?;
        Err(Error::other(format!("the server did not start:\n{said}")))
    }

    /// Where one of its ports is on this machine.
    fn port(&self, inside: &str) -> Result<SocketAddr> {
        Self::run(Command::new("podman").args(["port", &self.0, inside]))?.trim().parse().map_err(Error::other)
    }

    fn run(command: &mut Command) -> Result<String> {
        Self::told(command, &[])
    }

    /// Runs a command that reads this, and gives what it prints.
    fn told(command: &mut Command, text: &[u8]) -> Result<String> {
        Ok(String::from_utf8_lossy(&Tool(command).told(text)?).into_owned())
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        let _ = Command::new("podman").args(["rm", "--force", &self.0]).output();
    }
}

#[cfg(test)]
mod tests {
    use model::Size;

    use super::Image;

    #[test]
    fn a_server_that_counts_the_machine_is_seen() {
        let less = |said| Image::split(said).map(|all| all.0 < Image::MEMORY.0);
        assert_eq!(less("builds share memory all=341.3 MiB builds=2\n"), Some(true));
        assert_eq!(less("builds share memory all=20.7 GiB builds=2\n"), Some(false));
        assert_eq!(less("ink is up\n"), None);
        assert_eq!(Image::split("all=1 MiB"), Some(Size(1 << 20)));
    }
}
