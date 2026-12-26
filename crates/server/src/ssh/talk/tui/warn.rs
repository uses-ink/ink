use std::time::Duration;

use tui::Key;

/// What one who presses nothing is told before a visit ends: whoever reads slowly would lose their place without a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warn {
    /// How long before.
    pub before: Duration,
    pub says: &'static str,
    /// Whether they were told, and have pressed nothing since.
    pub given: bool,
}

impl Warn {
    const MINUTE: Duration = Duration::from_secs(60);

    /// The one for a visit that ends after so long: a minute before, or half of it where that is less.
    pub fn of(idle: Duration) -> Self {
        if idle / 2 >= Self::MINUTE {
            Self { before: Self::MINUTE, says: "this closes in a minute: any key keeps it open", given: false }
        } else {
            Self { before: idle / 2, says: "this closes soon: any key keeps it open", given: false }
        }
    }

    /// What is asked for with these keys: the one that answers the warning does nothing else, as it promises. To stop is
    /// meant.
    pub fn answered(&mut self, mut keys: Vec<Key>) -> Vec<Key> {
        if !keys.is_empty() && std::mem::take(&mut self.given) && keys.first() != Some(&Key::Stop) {
            keys.remove(0);
        }
        keys
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tui::Key;

    use super::Warn;

    #[test]
    fn only_the_first_key_after_it_is_spent_on_it_and_never_the_one_that_stops() {
        let (two, stop) = (vec![Key::Char('q'), Key::Char('2')], vec![Key::Stop]);
        let mut warn = Warn { given: true, ..Warn::of(Duration::from_secs(20)) };
        assert_eq!(warn.answered(Vec::new()), []);
        assert_eq!(warn.answered(two.clone()), [Key::Char('2')]);
        assert_eq!(warn.answered(two.clone()), two);
        warn.given = true;
        assert_eq!(warn.answered(stop.clone()), stop);
    }

    #[test]
    fn it_says_a_minute_only_when_there_is_one() {
        let long = Warn::of(Duration::from_secs(600));
        assert!(long.before == Duration::from_secs(60) && long.says.contains("in a minute"), "{long:?}");
        let short = Warn::of(Duration::from_secs(20));
        assert!(short.before == Duration::from_secs(10) && !short.says.contains("minute"), "{short:?}");
    }
}
