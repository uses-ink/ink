/// A part of some code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// What it is, when that is worth a colour.
    pub token: Option<Token>,
    /// Its text.
    pub text: String,
}

/// What a part of code is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::VariantArray)]
pub enum Token {
    /// A comment.
    Comment,
    /// Text in quotes.
    String,
    /// A number, or a name the language gives a value, such as `true`.
    Constant,
    /// A word of the language.
    Keyword,
    /// The name of something called.
    Function,
    /// The name of a type.
    Type,
    /// A line a diff adds.
    Inserted,
    /// A line a diff removes.
    Deleted,
}
