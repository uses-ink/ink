use std::fmt;

/// What is wrong at a place in a formula.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Flaw {
    /// Something opens here and never ends.
    Open,
    /// Something ends here that nothing opened.
    Close,
    /// Something is missing here.
    Missing,
    /// A second script on one side of a part.
    Twice,
    /// A second line of a fraction in one group, which could be meant two ways.
    Over,
    /// Where scripts go, said of what has none above and below it.
    Limits,
    /// A sign of tables outside of one.
    Cell,
    /// A kind of table ink does not have.
    Environment(String),
    /// The end of another table than the one that is open.
    End(String),
    /// No colour.
    Colour,
    /// No length.
    Length,
    /// No bracket, where one goes.
    Bracket,
    /// No columns of a table.
    Columns,
    /// A stroke through what is no sign.
    Stroke,
    /// A command among words.
    Words,
    /// A sign that means something to the language and nothing here.
    Stray(char),
    /// Code, where only math is drawn.
    Code,
    /// An argument that a function does not take.
    Argument,
    /// Fewer arguments than a function takes, or more.
    Count(usize),
}

impl fmt::Display for Flaw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open => f.write_str("this is never closed"),
            Self::Close => f.write_str("nothing is open that this closes"),
            Self::Missing => f.write_str("something is missing here"),
            Self::Twice => f.write_str("there is one on this side already: put the first in brackets"),
            Self::Over => f.write_str("there is a fraction here already: put one of the two in braces"),
            Self::Limits => f.write_str("this goes after a sum, an integral or a function"),
            Self::Cell => f.write_str("this parts the cells and rows of a table, and there is none here"),
            Self::Environment(name) => write!(f, "ink has no table called {name}"),
            Self::End(name) => write!(f, "{name} is still open here"),
            Self::Colour => f.write_str("a colour is a name, or # and six digits from 0 to f"),
            Self::Length => f.write_str("a length is a number and a unit, like 2em"),
            Self::Bracket => f.write_str("a bracket goes here, or a dot for none"),
            Self::Columns => f.write_str("columns are l, c or r, with | for a line between them"),
            Self::Stroke => f.write_str("a stroke goes through one sign or letter"),
            Self::Words => f.write_str("only words go here, and no commands"),
            Self::Stray(sign) => write!(f, "{sign} means nothing here"),
            Self::Code => f.write_str("# starts code, and ink draws math only"),
            Self::Argument => f.write_str("the function takes no such argument"),
            Self::Count(1) => f.write_str("the function takes one argument"),
            Self::Count(count) => write!(f, "the function takes {count} arguments"),
        }
    }
}
