use std::time::Duration;

/// The eyes of the little guy, who blinks when someone has just pressed a key. What moves for longer draws the eye from
/// what is read, and has a screen reader say his face over and over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eyes {
    Open,
    Shut,
}

impl Eyes {
    /// How long after a key they may still move.
    const LIVELY: Duration = Duration::from_secs(5);

    /// How long they stay as they are, so long after the last key; `None` when they are at rest.
    pub fn stay(self, since: Duration) -> Option<Duration> {
        match self {
            Self::Open => Some(Duration::from_secs(4)).filter(|open| since + *open < Self::LIVELY),
            Self::Shut => Some(Duration::from_millis(150)),
        }
    }

    /// As they are next.
    pub fn moved(self) -> Self {
        match self {
            Self::Open => Self::Shut,
            Self::Shut => Self::Open,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::Eyes;

    #[test]
    fn he_blinks_after_a_key_and_then_looks_on_with_open_eyes() {
        let (mut eyes, mut since, mut blinks) = (Eyes::Open, Duration::ZERO, 0);
        while let Some(stay) = eyes.stay(since) {
            since += stay;
            eyes = eyes.moved();
            blinks += usize::from(eyes == Eyes::Shut);
            assert!(since < Duration::from_secs(5), "nothing moves for longer than that by itself");
        }
        assert_eq!((eyes, blinks), (Eyes::Open, 1));
        assert!(Eyes::Shut.stay(Duration::from_secs(60)).is_some(), "they never stay shut");
    }
}
