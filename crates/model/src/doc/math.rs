use smol_str::SmolStr;
use unspliced::Length;
use unspliced::css::Color;

use super::Align;

/// A formula: what the writer typed, and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Formula {
    /// It as typed, for where only text can go.
    pub typed: String,
    /// Whether it stands on a line of its own.
    pub display: bool,
    /// Its parts, in reading order.
    pub parts: Vec<Part>,
}

/// A part of a formula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// A name: a variable, a constant or a function.
    Name(SmolStr, Slant),
    /// A number.
    Number(SmolStr),
    /// An operator, a relation, a bracket or a mark.
    Sign(Sign),
    /// Words inside a formula.
    Words(SmolStr),
    /// Empty room, as wide as this.
    Space(Length),
    /// Room above and below the line, with no width.
    Strut(Box<Strut>),
    /// Parts that count as one.
    Row(Vec<Part>),
    /// One part over another.
    Fraction(Box<Fraction>),
    /// A root.
    Root {
        /// What it is the root of.
        of: Box<Part>,
        /// Which root, when it is not the square one.
        degree: Option<Box<Part>>,
    },
    /// A part with small ones beside, or above and below it.
    Script(Box<Script>),
    /// Rows of cells.
    Table(Grid, Vec<Vec<Cell>>),
    /// Parts shown another way.
    Styled(Style, Vec<Part>),
}

impl FromIterator<Part> for Part {
    /// These as one part, in a row unless there is only one.
    fn from_iter<T: IntoIterator<Item = Part>>(parts: T) -> Self {
        let mut parts: Vec<Part> = parts.into_iter().collect();
        match parts.pop() {
            Some(only) if parts.is_empty() => only,
            last => {
                parts.extend(last);
                Self::Row(parts)
            }
        }
    }
}

/// Room above and below the line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Strut {
    /// Its height above the line.
    pub height: Option<Length>,
    /// Its depth below the line.
    pub depth: Option<Length>,
}

/// One part over another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fraction {
    /// The part above.
    pub over: Part,
    /// The part below.
    pub under: Part,
    /// How thick the line between them is, when that was said.
    pub bar: Option<Length>,
}

/// How a name leans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slant {
    /// As the browser shows a name: one letter leans.
    Usual,
    /// Upright, though it is one letter.
    Upright,
    /// Upright, and called on what follows, as `sin` is.
    Function,
}

/// An operator, a relation, a bracket or a mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sign {
    /// What is written.
    pub text: SmolStr,
    /// What it does, which decides the room around it.
    pub role: Role,
    /// Whether it grows with what is beside it.
    pub stretchy: bool,
    /// How tall it is, when that was said.
    pub size: Option<Box<Length>>,
}

impl Sign {
    /// A sign as tall as a letter.
    #[must_use]
    pub fn new(text: impl Into<SmolStr>, role: Role) -> Self {
        Self { text: text.into(), role, stretchy: false, size: None }
    }

    /// The same, growing with what is beside it.
    #[must_use]
    pub fn stretched(self) -> Self {
        Self { stretchy: true, ..self }
    }
}

/// What a sign does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Stands between two parts: `+`.
    Binary,
    /// Compares two parts: `=`.
    Relation,
    /// Sums, products and the like, larger on a line of their own.
    Large,
    /// The same, kept as small as in a sentence.
    Small,
    /// Opens a bracket.
    Open,
    /// Closes a bracket.
    Close,
    /// Anything else: a comma, a bar, a brace over a part.
    Plain,
}

/// A part with small ones around it; it has at least one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    /// What they belong to.
    pub of: Part,
    /// The lower one.
    pub low: Option<Part>,
    /// The upper one.
    pub high: Option<Part>,
    /// Where they stand.
    pub place: Place,
}

/// Where the small parts of a script stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Beside it.
    Beside,
    /// Right above and below it.
    Around,
    /// Above and below it where the formula is as large as on a line of its own, else beside it.
    Movable,
}

/// The language a formula is typed in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, strum::Display, strum::EnumString, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum Notation {
    /// `LaTeX`.
    #[default]
    Latex,
    /// The math of Typst.
    Typst,
}

/// How the cells of a table are set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grid {
    /// With room between them.
    Loose,
    /// With room between them, each as large as on a line of its own.
    Wide,
    /// In pairs that meet at a sign, as equations are, each as large as on a line of its own.
    Pairs,
    /// One under the other, each as large as on a line of its own.
    Lines,
    /// Close together, under a sum.
    Tight,
}

/// A cell of a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// What it holds.
    pub parts: Vec<Part>,
    /// How it is aligned; [`Align::None`] is as its table has it.
    pub align: Align,
    /// The lines around it.
    pub lines: Lines,
}

/// On which sides of a cell a line is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "the four sides are apart from each other")]
pub struct Lines {
    /// Before it.
    pub start: bool,
    /// After it.
    pub end: bool,
    /// Above it.
    pub above: bool,
    /// Below it.
    pub below: bool,
}

/// How parts are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// In a colour.
    Ink(Color),
    /// On a colour.
    Paper(Color),
    /// In a frame.
    Framed,
    /// Struck out, so that readers see what goes.
    Struck(Strike),
    /// With a line above.
    Overlined,
    /// With a line below.
    Underlined,
    /// As large as on a line of its own, or as in a sentence.
    Sized {
        /// On a line of its own.
        display: bool,
        /// How many times smaller, as scripts are.
        level: u32,
    },
}

/// The lines through a part that is struck out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Strike {
    /// From the bottom left to the top right.
    Up,
    /// From the top left to the bottom right.
    Down,
    /// Both.
    Cross,
}
