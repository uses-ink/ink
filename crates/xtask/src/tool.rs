use std::io::{Error, Result, Write as _};
use std::process::{Command, ExitStatus, Stdio};

/// A program of somebody else that a task needs. When it cannot be started, the error says which one, for the system does
/// not.
pub struct Tool<'a>(pub &'a mut Command);

impl Tool<'_> {
    /// Runs it to its end, and gives what it printed.
    pub fn said(self) -> Result<Vec<u8>> {
        self.told(&[])
    }

    /// The same of one that reads this.
    pub fn told(self, text: &[u8]) -> Result<Vec<u8>> {
        let mut child = self
            .0
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| self.missing(&error))?;
        if let Some(mut to) = child.stdin.take() {
            to.write_all(text)?;
        }
        let done = child.wait_with_output()?;
        if done.status.success() {
            return Ok(done.stdout);
        }
        let said = [done.stdout, done.stderr].concat();
        Err(Error::other(format!("{}\n{}", self.failed(done.status), String::from_utf8_lossy(&said))))
    }

    /// Runs it to its end where whoever waits sees what it prints.
    pub fn shown(self) -> Result<()> {
        let status = self.0.status().map_err(|error| self.missing(&error))?;
        if status.success() { Ok(()) } else { Err(Error::other(self.failed(status))) }
    }

    fn missing(&self, error: &Error) -> Error {
        Error::new(error.kind(), format!("{} could not be started: {error}", self.0.get_program().display()))
    }

    fn failed(&self, status: ExitStatus) -> String {
        format!("{:?} ended with {status}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::Tool;

    #[test]
    fn a_program_that_is_not_there_is_named() {
        let missing = Tool(&mut Command::new("no-such-program")).said().unwrap_err();
        assert!(missing.to_string().starts_with("no-such-program could not be started: "), "{missing}");
    }

    #[test]
    fn one_that_fails_is_heard() {
        let cargo = env!("CARGO");
        let failed = Tool(Command::new(cargo).arg("no-such-command")).said().unwrap_err().to_string();
        assert!(failed.contains("no-such-command") && failed.contains("ended with"), "{failed}");
    }
}
