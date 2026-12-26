use codex::styling::MathStyle;
use model::math::{Place, Role, Strike, Style};

use super::signs::SIGNS;
use super::table::COMMANDS;
use crate::fence::Frac;
use crate::letters::Font;

/// What a command does.
#[derive(Clone, Copy)]
pub enum Command {
    /// A letter, in the font of its place.
    Letter(&'static str),
    /// A sign between two parts.
    Binary(&'static str),
    /// A sign that compares two parts.
    Relation(&'static str),
    /// A sign that stands alone.
    Sign(&'static str),
    /// An opening bracket.
    Open(&'static str),
    /// A closing bracket.
    Close(&'static str),
    /// A bar, which may open or close.
    Fence(&'static str),
    /// A sum, an integral and their like.
    Large(&'static str),
    /// The same, small.
    Small(&'static str),
    /// An integral with its limits above and below.
    Intop,
    /// A name that is called on what follows, and where its scripts go.
    Function(&'static str, Place),
    /// Room, in eighteenths of the width of an m.
    Wide(f64),
    /// The space between two words.
    Gap,
    /// Height without width.
    Strut(f64),
    /// Room of a length that follows.
    Kern,
    /// Room of three lengths that follow.
    Box,
    /// An accent over a letter.
    Accent(char),
    /// A sign over the next part, as wide as it.
    Upper(char),
    /// A sign under the next part, as wide as it.
    Under(char),
    /// A line over the next part.
    Overline,
    /// A line under one part.
    Underline,
    /// An arrow as wide as what is over and under it.
    Reach(&'static str),
    /// One part over the other, or under it.
    Set(bool),
    /// A fraction of the next two parts.
    Fraction(Frac),
    /// The same, with its brackets, its line and its size said first.
    Genfrac,
    /// A fraction of all before it and all after.
    Over(Frac),
    /// A root.
    Root,
    /// A stroke through the next sign.
    Not,
    /// A frame.
    Boxed,
    /// Lines through what follows.
    Cancel(Strike),
    /// Rows under a sum.
    Substack,
    /// The word mod, in brackets.
    Pmod,
    /// Three dots, low before a comma.
    Dots,
    /// A bracket so many m tall.
    Tall(f64),
    /// The first of two brackets as tall as what they hold.
    Left,
    /// The second.
    Right,
    /// A bar as tall as the two around it.
    Middle,
    /// The start of a table.
    Begin,
    /// Its end.
    End,
    /// The start of a group.
    Group,
    /// Its end.
    Ungroup,
    /// The end of a row.
    Row,
    /// A line across a table.
    Rule,
    /// Nothing that shows.
    Nothing,
    /// Where the scripts of the part before it go.
    Place(Place),
    /// The size of the rest of the group.
    Size(Style),
    /// The font of the rest of the group.
    Switch(MathStyle),
    /// The font of the next part.
    Font(Option<Font>),
    /// The same, one font for all of it.
    Styled(MathStyle),
    /// The colour of the rest of the group.
    Color,
    /// A colour, and a part in it.
    Textcolor,
    /// A colour, and words on it.
    Colorbox,
    /// The colour of a frame, one inside it, and words on that.
    Fcolorbox,
    /// The next part, as a sign that does this.
    Class(Option<Role>),
    /// A function of the name that follows.
    Operator,
    /// Words, in a font.
    Text(Option<MathStyle>),
}

impl Command {
    pub fn named(name: &str) -> Option<Self> {
        SIGNS.get(name).or_else(|| COMMANDS.get(name))
    }
}
