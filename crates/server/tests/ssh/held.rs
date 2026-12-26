//! Another process that takes a lock and is stopped with it, as a command of the host is by Ctrl-Z.

use std::io::{BufRead as _, BufReader};
use std::process::{Child, Command, Stdio};

/// The process, killed with this.
pub struct Held(Child);

impl Held {
    /// Returns once the other has the lock on the file or folder at `path`.
    pub fn lock(path: &str) -> Self {
        let script = r#"if [ -d "$0" ]; then exec 9<"$0"; else exec 9>>"$0"; fi; flock -x 9; echo held; kill -STOP $$"#;
        let mut other = Command::new("sh").arg("-c").arg(script).arg(path).stdout(Stdio::piped()).spawn().unwrap();
        let mut said = String::new();
        BufReader::new(other.stdout.take().unwrap()).read_line(&mut said).unwrap();
        assert_eq!(said, "held\n");
        Self(other)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
