use jiff::Timestamp;

use super::found::{Found, Verdict};

/// What `check --json` says: the rows it would draw, as facts.
#[derive(Debug, serde::Serialize)]
pub struct Report {
    /// Every finding, in the order they were made.
    found: Vec<Finding>,
}

#[derive(Debug, serde::Serialize)]
struct Finding {
    /// What it is about: the first word of its row.
    subject: &'static str,
    /// Which finding of that subject it is, a name that stays when the words change.
    name: &'static str,
    verdict: Verdict,
    /// The words of its row.
    says: String,
    /// What to do about it, when there is something.
    fix: Option<String>,
    /// The last day of the certificate, on a finding about one.
    ends: Option<Timestamp>,
}

impl From<&[Found]> for Report {
    fn from(found: &[Found]) -> Self {
        let found = found.iter().map(|found| Finding {
            subject: found.subject(),
            name: found.into(),
            verdict: found.verdict(),
            says: found.to_string(),
            fix: found.fix(),
            ends: found.ends(),
        });
        Self { found: found.collect() }
    }
}
