use std::str::FromStr;

use tracing::level_filters::LevelFilter;
use tracing_subscriber::filter::Targets;

/// How much is logged of everything, which is `info` unless it is said, and of parts of it that differ: `warn,ink_server::command=info`.
///
/// `Targets` reads the same, but takes a level that is mistyped for a part of the program, and logs nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Levels {
    all: LevelFilter,
    parts: Vec<(String, LevelFilter)>,
}

/// A text that is no level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LevelError {
    #[error("a level is off, error, warn, info, debug or trace")]
    Unknown,
    #[error("a level without a part is for everything, and there is one already")]
    Twice,
    #[error("the part of the program is missing before the =")]
    Part,
}

impl Levels {
    fn one(text: &str) -> Result<LevelFilter, LevelError> {
        text.parse().map_err(|_| LevelError::Unknown)
    }

    /// The most that is logged of anything.
    pub fn most(&self) -> LevelFilter {
        self.parts.iter().map(|(_, level)| *level).fold(self.all, Ord::max)
    }
}

impl From<&Levels> for Targets {
    fn from(levels: &Levels) -> Self {
        Self::new().with_default(levels.all).with_targets(levels.parts.iter().cloned())
    }
}

impl FromStr for Levels {
    type Err = LevelError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (mut all, mut parts) = (None, Vec::new());
        for one in text.split(',') {
            match one.split_once('=') {
                Some(("", _)) => return Err(LevelError::Part),
                Some((part, level)) => parts.push((part.to_owned(), Self::one(level)?)),
                None if all.replace(Self::one(one)?).is_some() => return Err(LevelError::Twice),
                None => {}
            }
        }
        Ok(Self { all: all.unwrap_or(LevelFilter::INFO), parts })
    }
}

#[cfg(test)]
mod tests {
    use tracing::level_filters::LevelFilter;

    use super::{LevelError, Levels};

    #[test]
    fn a_level_is_for_everything_or_for_a_part() {
        let levels: Levels = "warn,ink_server::command=debug".parse().unwrap();
        assert_eq!((levels.all, levels.most()), (LevelFilter::WARN, LevelFilter::DEBUG));
        let one: Levels = "ink_server=info".parse().unwrap();
        assert_eq!((one.all, one.most()), (LevelFilter::INFO, LevelFilter::INFO));
        for wrong in ["loud", "warn,loud", "ink_server=loud"] {
            assert_eq!(wrong.parse::<Levels>(), Err(LevelError::Unknown), "{wrong}");
        }
        assert_eq!("warn,error".parse::<Levels>(), Err(LevelError::Twice));
        assert_eq!("=debug".parse::<Levels>(), Err(LevelError::Part));
    }
}
