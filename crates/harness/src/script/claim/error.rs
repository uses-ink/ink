/// Why a line of a case is no claim.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// A quote or backtick never closed.
    #[error("unclosed {quote} in {text:?}")]
    Unclosed { quote: char, text: String },
    /// No colon after the subject.
    #[error("{line:?} has no `: ` after its subject")]
    Subject { line: String },
    /// No form of claim reads like this.
    #[error("no such {family} claim; see docs/work/testing/cases.md")]
    Unknown { family: &'static str },
    /// One kind of word where another belongs.
    #[error("expected {wanted}, found {found}")]
    Expected { wanted: String, found: String },
    /// An absence that a typo in the selector would also pass.
    #[error("a typo would pass this too; to say nothing matches, write lacks `{selector}`")]
    Vacuous { selector: String },
}

impl Error {
    /// `wanted` was expected where `found` stands.
    pub fn expected(wanted: impl std::fmt::Display, found: impl std::fmt::Debug) -> Self {
        Self::Expected { wanted: wanted.to_string(), found: format!("{found:?}") }
    }
}
