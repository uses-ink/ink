//! The steps every width in a terminal is one of, in columns.

/// How far a page is from the edge, and two columns from each other.
pub const EDGE: u16 = 2;
/// The space between two keys.
pub const APART: u16 = 3;
/// The narrowest on which two things go next to each other.
pub const SPLIT: u16 = 90;
/// Under this a screen is narrow, and what can be done without goes.
pub const NARROW: u16 = 60;
