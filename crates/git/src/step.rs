use std::io::Write;

use exn::ResultExt;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufRead, AsyncBufReadExt as _, AsyncReadExt as _};

use crate::error::{Error, Refusal, Result};
use crate::note::Left;

/// One step to a folder that holds what a commit does, as the process that reads the push says it: a line of JSON,
/// and after that of a file its bytes. Names are as pushed, and not checked yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    /// All that was packed is here. The rest is said once nothing more comes in.
    Whole,
    /// The last push had this file, and this one does not.
    Gone { name: String },
    /// A file, whether it is new or not.
    File { name: String, bytes: u64 },
    /// Something ink does not keep.
    Left { name: String, why: Left },
    /// The push cannot be taken, and what that was found out from. Nothing follows.
    Refused { why: Refusal, from: Option<String> },
    /// That was all.
    End,
}

impl Step {
    /// The most bytes of one, a file's own aside: a name as JSON takes six for one at most, and there is room for a reason.
    pub const LINE: u64 = 8 * Self::NAME as u64;

    /// The longest name that is said, in bytes: Linux opens no longer one (`PATH_MAX`).
    pub const NAME: usize = 4096;

    /// Says it, with the bytes of a file.
    pub fn write(&self, to: &mut impl Write, bytes: &[u8]) -> std::io::Result<()> {
        serde_json::to_writer(&mut *to, self)?;
        to.write_all(b"\n")?;
        to.write_all(bytes)
    }

    /// Reads what another process said, in no more than `most` bytes. That it ends early is how a crash looks from
    /// here.
    pub async fn read(from: &mut (impl AsyncBufRead + Unpin), most: u64) -> Result<Self> {
        let mut line = Vec::new();
        from.take(most).read_until(b'\n', &mut line).await.or_raise(|| Error::Crash)?;
        serde_json::from_slice(&line).or_raise(|| Error::Crash)
    }

    /// Reads the bytes of a file, of which there are no more than `most`.
    pub async fn bytes(from: &mut (impl AsyncBufRead + Unpin), bytes: u64, most: u64) -> Result<Vec<u8>> {
        if bytes > most {
            exn::bail!(Error::Crash);
        }
        let mut all = Vec::new();
        from.take(bytes).read_to_end(&mut all).await.or_raise(|| Error::Crash)?;
        if all.len() as u64 == bytes { Ok(all) } else { exn::bail!(Error::Crash) }
    }
}

#[cfg(test)]
mod tests {
    use super::Step;
    use crate::error::{Error, Refusal};
    use crate::note::Left;

    #[tokio::test]
    async fn steps_come_out_as_they_went_in() {
        let name = || "a \"b\"\n.md".to_owned();
        let steps = [
            (Step::Whole, &b""[..]),
            (Step::Gone { name: name() }, b""),
            (Step::File { name: name(), bytes: 3 }, b"{\n\n"),
            (Step::Left { name: name(), why: Left::Big { limit: 7 } }, b""),
            (Step::Refused { why: Refusal::Many { limit: 3 }, from: Some("x".to_owned()) }, b""),
            (Step::End, b""),
        ];
        let mut said = Vec::new();
        for (step, bytes) in &steps {
            step.write(&mut said, bytes).unwrap();
        }
        let mut from = &said[..];
        for (step, bytes) in &steps {
            assert_eq!(&Step::read(&mut from, 99).await.unwrap(), step);
            if let Step::File { bytes: length, .. } = step {
                assert_eq!(&Step::bytes(&mut from, *length, 3).await.unwrap(), bytes);
            }
        }
        for end in [&b""[..], b"\"en", b"\"end\"x\n", b"      \"end\"\n"] {
            assert_eq!(*Step::read(&mut &*end, 6).await.unwrap_err(), Error::Crash);
        }
        assert_eq!(*Step::bytes(&mut &b"ab"[..], 3, 3).await.unwrap_err(), Error::Crash);
        assert_eq!(*Step::bytes(&mut &b"abcd"[..], 4, 3).await.unwrap_err(), Error::Crash);
    }
}
