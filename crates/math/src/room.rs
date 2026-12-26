//! Lengths, and the empty room they measure.

use model::math::Part;
use unspliced::Length;
use unspliced::css::{Num, Unit, unit};

/// No length at all.
pub const NONE: Length = Length::new(Num::whole(0).of(unit::em));

/// A length; nothing when it is less than none, which no browser draws.
pub fn length(value: f64, unit: Unit) -> Option<Length> {
    (value >= 0.0).then(|| Length::checked(Num::rounded(value).of(unit)).ok()).flatten()
}

/// The room before a function and before a differential, in ems.
pub const THIN: f64 = 1.0 / 6.0;

/// Room as wide as so many letters m.
pub fn ems(ems: f64) -> Part {
    Part::Space(Length::new(Num::rounded(ems).of(unit::em)))
}
