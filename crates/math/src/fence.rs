use model::math::{Fraction, Part, Place, Role, Script, Sign, Style};
use smol_str::SmolStr;
use unspliced::Length;

use crate::room;

/// Two brackets, either of which may be missing, as tall as what is between them.
#[derive(Clone, Default)]
pub struct Fence {
    pub open: Option<SmolStr>,
    pub close: Option<SmolStr>,
}

impl Fence {
    pub fn new(open: impl Into<SmolStr>, close: impl Into<SmolStr>) -> Self {
        Self { open: Some(open.into()), close: Some(close.into()) }
    }

    /// The two, as tall as what is between them.
    pub fn signs(self) -> (Option<Part>, Option<Part>) {
        let sign = |role| move |text| Part::Sign(Sign::new(text, role).stretched());
        (self.open.map(sign(Role::Open)), self.close.map(sign(Role::Close)))
    }

    /// These parts between the two, as one.
    pub fn around(self, parts: Vec<Part>) -> Part {
        if self.open.is_none() && self.close.is_none() {
            return Part::from_iter(parts);
        }
        let mut row = Vec::with_capacity(parts.len() + 2);
        let (open, close) = self.signs();
        row.extend(open);
        row.extend(parts);
        row.extend(close);
        fit(&mut row);
        Part::Row(row)
    }
}

/// Lets the brackets and bars of a row stay small when nothing between them is tall: browsers have a wider form of
/// them for what grows, even by nothing.
pub fn fit(row: &mut [Part]) {
    let grows = |part: &Part| matches!(part, Part::Sign(Sign { stretchy: true, size: None, .. }));
    if !row.iter().all(|part| grows(part) || flat(part)) {
        return;
    }
    for part in row {
        if let Part::Sign(sign) = part {
            sign.stretchy = false;
        }
    }
}

/// Whether a part is as tall as a letter; one with flat scripts beside it is.
fn flat(part: &Part) -> bool {
    match part {
        Part::Name(..) | Part::Number(_) | Part::Words(_) | Part::Space(_) => true,
        Part::Sign(Sign { role, stretchy, size, .. }) => !stretchy && size.is_none() && *role != Role::Large,
        Part::Row(parts) | Part::Styled(Style::Ink(_) | Style::Sized { .. }, parts) => parts.iter().all(flat),
        Part::Script(script) => {
            let Script { of, low, high, place } = &**script;
            let accent = |part: &Part| matches!(part, Part::Sign(sign) if !sign.text.starts_with(|sign| matches!(sign, '\u{2322}'..='\u{23e1}')));
            let small = match place {
                Place::Beside => low.iter().chain(high).all(flat),
                _ => low.is_none() && high.iter().all(accent),
            };
            small && flat(of)
        }
        _ => false,
    }
}

/// What is around the two parts of a fraction.
#[derive(Clone, Copy)]
pub struct Frac {
    pub open: Option<char>,
    pub close: Option<char>,
    /// How thick the line between them is, when that was said.
    pub bar: Option<Length>,
    pub size: Option<Style>,
}

impl Frac {
    pub const PLAIN: Self = Self { open: None, close: None, bar: None, size: None };
    pub const ATOP: Self = Self { bar: Some(room::NONE), ..Self::PLAIN };
    pub const BINOM: Self = Self { open: Some('('), close: Some(')'), ..Self::ATOP };

    pub const fn sized(self, size: Style) -> Self {
        Self { size: Some(size), ..self }
    }

    /// The fraction of two parts.
    pub fn part(self, over: Part, under: Part) -> Part {
        let part = Part::Fraction(Box::new(Fraction { over, under, bar: self.bar }));
        let part = match self.size {
            Some(size) => Part::Styled(size, vec![part]),
            None => part,
        };
        let sign = |sign: char| SmolStr::from_iter([sign]);
        Fence { open: self.open.map(sign), close: self.close.map(sign) }.around(vec![part])
    }
}
