/// A day as many type it, with its year last: `26-12-2026`. It is told of and never read, for one half of the world
/// puts the day first and the other the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearLast;

impl YearLast {
    /// What stands between its numbers.
    const BETWEEN: [char; 3] = ['-', '/', '.'];

    /// Whether a text is one.
    #[must_use]
    pub fn is(text: &str) -> bool {
        Self::opening(text).is_some_and(|day| day == text)
    }

    /// The one a text opens with.
    #[must_use]
    pub fn opening(text: &str) -> Option<&str> {
        let end = text.find(|c: char| !c.is_ascii_digit() && !Self::BETWEEN.contains(&c)).unwrap_or(text.len());
        let day = text.get(..end)?.trim_end_matches(Self::BETWEEN);
        let between = day.chars().find(|c| Self::BETWEEN.contains(c))?;
        let mut numbers = day.split(between).map(|number| Some((number.len(), number.parse::<u16>().ok()?)));
        let [first, second, year] = [numbers.next()??, numbers.next()??, numbers.next()??];
        let short = |(digits, number): (usize, u16)| digits <= 2 && (1..=31).contains(&number);
        let months = first.1.min(second.1) <= 12;
        (numbers.next().is_none() && short(first) && short(second) && months && year.0 == 4).then_some(day)
    }
}

#[cfg(test)]
mod tests {
    use super::YearLast;

    #[test]
    fn a_day_with_its_year_last_is_known_by_its_shape() {
        for day in ["26-12-2026", "12/26/2026", "5.5.2026"] {
            assert!(YearLast::is(day), "{day}");
        }
        for text in ["2026-12-26", "26-12/2026", "26-13-2026", "26-12-26", "26-12-20261", "1-2-2026x", "13-14-2026"] {
            assert!(!YearLast::is(text), "{text}");
        }
        assert_eq!(YearLast::opening("26-12-2026-winter"), Some("26-12-2026"));
    }
}
