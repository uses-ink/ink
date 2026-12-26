use std::ops::Range;

/// A text someone wrote and the part of it an error is about, for the error to be drawn on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Excerpt {
    /// Where it is from: a file, or the option it was given to.
    pub origin: String,
    /// The text.
    pub text: String,
    /// The bytes of it the error is about.
    pub span: Range<usize>,
    /// What is wrong there.
    pub label: String,
}
