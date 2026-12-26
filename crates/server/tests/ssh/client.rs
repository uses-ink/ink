//! The clients of this machine, as they are run against a town.

use std::ffi::OsStr;
use std::io::Write as _;
use std::process::{Command, Stdio};

use russh::keys::ssh_key::LineEnding;

use crate::town::{Done, Town};

impl Town {
    /// The options that keep a client off the settings and keys of whoever runs the tests.
    pub fn client(&self, program: &str, who: &str) -> Command {
        let key = self.temp.path().join(who);
        Self::key(who).write_openssh_file(&key, LineEnding::LF).unwrap();
        let mut client = Command::new(program);
        client.args(["-F", "none", "-i"]).arg(key).current_dir(self.temp.path()).env_remove("SSH_AUTH_SOCK");
        let port = format!("Port={}", self.port);
        for option in [
            port.as_str(),
            "IdentitiesOnly=yes",
            "StrictHostKeyChecking=no",
            "UserKnownHostsFile=/dev/null",
            "LogLevel=ERROR",
            "SetEnv=NO_COLOR=1",
        ] {
            client.args(["-o", option]);
        }
        client
    }

    pub fn feed(mut client: Command, input: &[u8]) -> Done {
        let mut child = client.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        // One refused stops reading before it has everything.
        let _ = child.stdin.take().unwrap().write_all(input);
        Done::of(child.wait_with_output().unwrap())
    }

    pub fn ssh(&self, who: &str, command: &[&str], input: &[u8]) -> Done {
        let mut client = self.client("ssh", who);
        client.arg("127.0.0.1").args(command);
        Self::feed(client, input)
    }

    /// Runs `ssh` to sign up, as in a terminal, with these keys pressed.
    pub fn typed(&self, who: &str, keys: &str) -> Done {
        let mut client = self.client("ssh", who);
        client.args(["-tt", "join@127.0.0.1"]);
        Self::feed(client, keys.as_bytes())
    }

    pub fn sftp(&self, who: &str, batch: &str) -> Done {
        let mut client = self.client("sftp", who);
        client.args(["-b", "-", "127.0.0.1"]);
        Self::feed(client, batch.as_bytes())
    }

    pub fn scp(&self, who: &str, words: &[&str], to: &str) -> Done {
        let mut client = self.client("scp", who);
        client.args(words).arg(format!("127.0.0.1:{to}"));
        Self::feed(client, b"")
    }

    /// Runs rsync with these words, the last of which is where to.
    pub fn rsync(&self, who: &str, words: &[&str], to: &str) -> Done {
        self.carried(who, &[], words, to)
    }

    /// As an rsync of 3.0 or 3.1 does it, which never says that it can agree on sums or compression.
    pub fn older_rsync(&self, who: &str, words: &[&str], to: &str) -> Done {
        const UNSAY: &str = r#"words=()
for word; do
    [[ $word == -*e.* ]] && word=${word%%e.*}e.$(tr -d v <<<"${word#*e.}")
    words+=("$word")
done
exec "${words[@]}"
"#;
        self.write("older.sh", UNSAY);
        self.carried(who, &["bash", "older.sh"], words, to)
    }

    fn carried(&self, who: &str, through: &[&str], words: &[&str], to: &str) -> Done {
        let ssh = self.client("ssh", who);
        let through = through.iter().map(OsStr::new);
        let carrier: Vec<_> = through.chain([ssh.get_program()]).chain(ssh.get_args()).collect();
        let mut client = Command::new("rsync");
        client.arg("-e").arg(carrier.join(OsStr::new(" "))).args(words).arg(format!("127.0.0.1:{to}"));
        client.current_dir(self.temp.path()).env_remove("SSH_AUTH_SOCK");
        Self::feed(client, b"")
    }

    /// Runs git in a folder of this machine, with none of the settings of whoever runs the tests.
    pub fn git(&self, folder: &str, words: &[&str]) -> Done {
        self.git_by("wren", folder, words)
    }

    /// The same with the key of `who`.
    pub fn git_by(&self, who: &str, folder: &str, words: &[&str]) -> Done {
        let ssh = self.client("ssh", who);
        let carrier: Vec<_> = std::iter::once(ssh.get_program()).chain(ssh.get_args()).collect();
        let mut client = Command::new("git");
        client.args(["-c", "init.defaultBranch=main", "-c", "protocol.file.allow=always"]).args(words);
        client.current_dir(self.temp.path().join(folder)).env("GIT_SSH_COMMAND", carrier.join(OsStr::new(" ")));
        client.env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").env_remove("SSH_AUTH_SOCK");
        for who in ["AUTHOR", "COMMITTER"] {
            client.env(format!("GIT_{who}_NAME"), "wren").env(format!("GIT_{who}_EMAIL"), "wren@localhost");
        }
        Self::feed(client, b"")
    }

    /// Runs rsync from one folder of this machine to another.
    pub fn local_rsync(&self, words: &[&str]) -> Done {
        let mut client = Command::new("rsync");
        client.args(words).current_dir(self.temp.path());
        Self::feed(client, b"")
    }

    /// Asks for files with rsync, into a folder of the client.
    pub fn fetch(&self, who: &str, from: &str) -> Done {
        let ssh = self.client("ssh", who);
        let carrier: Vec<_> = std::iter::once(ssh.get_program()).chain(ssh.get_args()).collect();
        let mut client = Command::new("rsync");
        client.arg("-e").arg(carrier.join(OsStr::new(" "))).args(["-r", &format!("127.0.0.1:{from}"), "fetched/"]);
        client.current_dir(self.temp.path());
        Self::feed(client, b"")
    }
}
