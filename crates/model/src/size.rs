use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A number of bytes, as people write it: `50 MiB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Size(pub u64);

/// Why a text is not a [`Size`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SizeError {
    /// It is no number with a unit that is known, or more than there can be.
    #[error("a size is a whole number of B, KiB, MiB or GiB, like 50MiB")]
    Unread,
    /// A number alone, which would be bytes: one who types `250` means `MiB`.
    #[error("say the unit: {0}MiB, or {0}B for so many bytes")]
    Bare(u64),
}

impl Size {
    /// The units, largest first, and the bytes in one of each.
    const UNITS: [(&'static str, u64); 4] = [("GiB", 1 << 30), ("MiB", 1 << 20), ("KiB", 1 << 10), ("B", 1)];

    /// How many that is in memory, the longest there is when it is longer.
    #[must_use]
    pub fn bytes(self) -> usize {
        usize::try_from(self.0).unwrap_or(usize::MAX)
    }
}

impl From<usize> for Size {
    fn from(bytes: usize) -> Self {
        Self(u64::try_from(bytes).unwrap_or(u64::MAX))
    }
}

/// In the largest unit it holds one of, to a tenth, rounded down.
impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unit = Self::UNITS.into_iter().find(|(_, unit)| self.0 >= *unit);
        let (name, unit) = unit.unwrap_or(("B", 1));
        write!(f, "{}", self.0 / unit)?;
        let tenth = u128::from(self.0 % unit) * 10 / u128::from(unit);
        if tenth > 0 {
            write!(f, ".{tenth}")?;
        }
        // The alternate form is as one types it, `50MiB`.
        let space = if f.alternate() { "" } else { " " };
        write!(f, "{space}{name}")
    }
}

impl FromStr for Size {
    type Err = SizeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
        let (count, unit) = text.split_at(end);
        let count: u64 = count.parse().map_err(|_| SizeError::Unread)?;
        let name = unit.trim_start();
        // Nothing at all needs no unit.
        if name.is_empty() {
            return if count == 0 { Ok(Self(0)) } else { Err(SizeError::Bare(count)) };
        }
        let unit = Self::UNITS.into_iter().find(|(unit, _)| unit.eq_ignore_ascii_case(name));
        let (_, bytes) = unit.ok_or(SizeError::Unread)?;
        count.checked_mul(bytes).map(Self).ok_or(SizeError::Unread)
    }
}

#[cfg(test)]
mod tests {
    use super::{Size, SizeError};

    #[test]
    fn a_size_is_shown_as_people_write_it() {
        for (bytes, shown) in
            [(0, "0 B"), (1023, "1023 B"), (1536, "1.5 KiB"), (50 << 20, "50 MiB"), ((1 << 30) + 1, "1 GiB")]
        {
            assert_eq!(Size(bytes).to_string(), shown);
        }
        assert_eq!(Size(u64::MAX).to_string(), "17179869183.9 GiB");
    }

    #[test]
    fn a_size_is_read_with_its_unit_and_nothing_without_one() {
        for (typed, bytes) in [("50MiB", 50 << 20), ("50 mib", 50 << 20), ("0", 0), ("7B", 7), ("2GiB", 2 << 30)] {
            assert_eq!(typed.parse(), Ok(Size(bytes)), "{typed}");
        }
        assert_eq!("250".parse::<Size>(), Err(SizeError::Bare(250)));
        for typed in ["", "MiB", "1.5MiB", "-1", "5 parsecs", "99999999999GiB"] {
            assert_eq!(typed.parse::<Size>(), Err(SizeError::Unread), "{typed}");
        }
    }

    #[test]
    fn one_that_is_to_be_typed_has_no_space() {
        assert_eq!(format!("{:#}", Size(50 << 20)), "50MiB");
        assert_eq!(Size(50 << 20).to_string(), "50 MiB");
    }
}
