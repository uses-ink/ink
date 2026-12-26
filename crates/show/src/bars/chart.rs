use unicode_width::UnicodeWidthStr as _;

use super::{Bars, HEIGHTS};
use crate::style::Tone;
use crate::words::{Line, Words};

/// Numbers side by side over a few lines, as wide as there is room, with how high the highest is beside it. Where there is
/// too little room for one bar each, a bar is of as many as it takes, all alike, and that is said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chart {
    /// How high each bar is.
    pub values: Vec<u64>,
    /// What each is of, more than one: `days`.
    pub pace: &'static str,
    /// What one bar says of several.
    pub join: Join,
    /// What is under the first one.
    pub first: Words,
    /// What is under the last one.
    pub last: Words,
    /// What is said of the highest value, where one stands out.
    pub most: Option<String>,
}

/// What several numbers after each other come to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Join {
    /// All of them together: they count what happened.
    Sum,
    /// The last: they tell how it stood.
    Last,
}

impl Join {
    fn of(self, values: &[u64]) -> u64 {
        match self {
            Self::Sum => values.iter().sum(),
            Self::Last => values.last().copied().unwrap_or(0),
        }
    }
}

impl Chart {
    /// How many lines the highest bar takes.
    const TALL: usize = 5;
    /// The most columns from one bar to the next.
    const STEP: usize = 4;

    /// One bar for so many of the values, so that no more than `room` of them are left.
    fn joined(&self, room: usize) -> (usize, Vec<u64>) {
        let by = self.values.len().div_ceil(room.max(1)).max(1);
        // From the end, so that it is the first bar that may be of fewer.
        let mut bars: Vec<u64> = self.values.rchunks(by).map(|values| self.join.of(values)).collect();
        bars.reverse();
        (by, bars)
    }

    /// The columns it takes with the scale beside it and a blank between its bars.
    pub(crate) fn least(&self) -> usize {
        let dates = self.first.text().width() + self.last.text().width() + 1;
        let scale = self.values.iter().max().unwrap_or(&0).to_string().len() + 1;
        scale + (self.values.len() * 2).saturating_sub(1).max(dates)
    }

    /// What it says on one line, in letters every terminal has a sign for.
    pub(crate) fn line(&self, room: usize) -> Line {
        let (_, bars) = self.joined(room);
        Bars(&bars).to_string().into()
    }

    /// Its lines, of which none is wider than so many columns, as far as there is one for each bar.
    pub(crate) fn lines(&self, room: usize) -> Vec<Line> {
        // The number of the highest bar stands beside it. Joined bars are higher, and may need one more letter.
        let digits = |bars: &[u64]| bars.iter().max().unwrap_or(&0).to_string().len();
        let wide = digits(&self.joined(room.saturating_sub(digits(&self.values) + 1)).1);
        let room = room.saturating_sub(wide + 1);
        let (by, bars) = self.joined(room);
        let most = bars.iter().copied().max().unwrap_or(0);
        let step = (room / bars.len().max(1)).clamp(1, Self::STEP);
        // Bars with a blank between them, once there is room for one.
        let (bar, gap) = if step > 1 { (step - 1, 1) } else { (1, 0) };
        let full = u64::try_from(Self::TALL * HEIGHTS.len()).unwrap_or(u64::MAX);
        // The lowest letter is for nothing, so anything at all is the one above it.
        let parts = |n: u64| match n {
            0 => 0,
            n => usize::try_from(n.saturating_mul(full).div_ceil(most.max(1))).unwrap_or(0).max(2),
        };
        let row = |row: usize| {
            let scale = match row {
                0 => "0".to_owned(),
                _ if row + 1 == Self::TALL && most > 0 => most.to_string(),
                _ => String::new(),
            };
            let line = Line::from(Tone::Quiet.say(format!("{scale:>wide$} ")));
            bars.iter().enumerate().fold(line, |line, (nth, value)| {
                let over = parts(*value).saturating_sub(row * HEIGHTS.len()).min(HEIGHTS.len());
                let (letter, tone) = match over.checked_sub(1).and_then(|over| HEIGHTS.get(over)) {
                    Some(letter) => (*letter, Tone::Note),
                    // A line to stand on, where there is nothing.
                    None if row == 0 => ('▁', Tone::Quiet),
                    None => (' ', Tone::Quiet),
                };
                let blank = if nth == 0 { 0 } else { gap };
                line.and(" ".repeat(blank)).and(tone.say(String::from(letter).repeat(bar)))
            })
        };
        let (under, more) = self.under(by, step, (bars.len() * step).saturating_sub(gap), room);
        let under = [Some(under), more].into_iter().flatten().map(|line| Line::from(" ".repeat(wide + 1)).then(line));
        (0..Self::TALL).rev().map(row).chain(under).collect()
    }

    /// When it begins and ends, and between them how much one bar is of when it is of more than one, or else when the highest
    /// was. That has a line of its own where there is no room for it.
    fn under(&self, by: usize, step: usize, wide: usize, room: usize) -> (Line, Option<Line>) {
        let (first, last) = (Line::from(self.first.clone()), Line::from(self.last.clone()));
        let between = wide.saturating_sub(first.width() + last.width()).max(1);
        // Of two alike the first, and none that is named already.
        let most = self.values.iter().max().and_then(|most| self.values.iter().position(|value| value == most));
        let most = most.filter(|at| (1..self.values.len().saturating_sub(1)).contains(at)).zip(self.most.clone());
        let apart = most.clone().map(|(at, says)| {
            let count = self.values.get(at).copied().unwrap_or_default();
            Line::from(Tone::Quiet.say(format!("most on {says}: {count}")))
        });
        if by == 1 {
            let place = most.and_then(|(at, says)| {
                let says = Line::from(Tone::Quiet.say(says));
                let left = (at * step).checked_sub(first.width()).filter(|left| *left > 1)?;
                let right = between.checked_sub(left + says.width()).filter(|right| *right > 1)?;
                Some((left, says, right))
            });
            return match place {
                Some((left, says, right)) => {
                    (first.and(" ".repeat(left)).then(says).and(" ".repeat(right)).then(last), None)
                }
                None => (first.and(" ".repeat(between)).then(last), apart),
            };
        }
        let each = Line::from(Tone::Quiet.say(format!("{by} {} a bar", self.pace)));
        let blank = between.max((each.width() + 2).min(room.saturating_sub(first.width() + last.width())));
        let under = match blank.checked_sub(each.width() + 2) {
            Some(more) => {
                let left = 1 + more / 2;
                first.and(" ".repeat(left)).then(each).and(" ".repeat(1 + more - more / 2)).then(last)
            }
            // It says when it begins and how much a bar is; that it ends now goes without saying.
            None => first.and("  ").then(each),
        };
        (under, apart)
    }
}

#[cfg(test)]
mod tests {
    use super::{Chart, Join};
    use crate::Screen;

    fn chart(values: Vec<u64>) -> Chart {
        Chart { values, pace: "days", join: Join::Sum, first: "then".into(), last: "now".into(), most: None }
    }

    fn drawn(chart: &Chart, room: usize) -> Vec<String> {
        chart.lines(room).iter().map(|line| line.draw(&Screen::plain())).collect()
    }

    #[test]
    fn a_chart_is_as_wide_as_there_is_room_and_says_how_high_it_is() {
        let few = chart(vec![0, 1, 20, 40]);
        assert_eq!(drawn(&few, 7), ["40    █", "      █", "     ▄█", "     ██", " 0 ▁▂██", "   then now"]);
        assert_eq!(drawn(&few, 80).first().map(String::as_str), Some("40             ███"));
        assert_eq!(drawn(&few, 80).last().map(String::as_str), Some("   then        now"));
        assert_eq!(
            drawn(&chart(vec![0, 1, 900]), 7).get(4).map(String::as_str),
            Some("  0 ▁▂█"),
            "little is not nothing"
        );
        assert!(drawn(&chart(Vec::new()), 0).iter().all(|line| line.chars().count() <= 12));
        assert_eq!(drawn(&chart(vec![0, 0]), 9).first().map(|line| line.trim_end()), Some(""), "nothing is no height");
    }

    #[test]
    fn where_there_is_no_room_for_one_bar_each_all_bars_are_of_as_many_and_it_is_said() {
        let many = chart(vec![1; 90]);
        let lines = drawn(&many, 36);
        assert!(lines.iter().all(|line| line.chars().count() <= 36), "{lines:#?}");
        assert_eq!(lines.first().map(String::as_str), Some(&*format!("3 {}", "█".repeat(30))));
        assert_eq!(lines.last().map(String::as_str), Some("  then     3 days a bar      now"));
        let stood = Chart { join: Join::Last, values: vec![1, 2, 3, 4], ..many };
        assert!(drawn(&stood, 4).first().is_some_and(|line| line.starts_with('4')), "how it stood is not added up");
    }

    #[test]
    fn the_highest_is_named_under_it_or_on_a_line_of_its_own() {
        let mut values = vec![1; 30];
        values.splice(12..13, [7]);
        let named = Chart { most: Some("Dec 3".to_owned()), ..chart(values) };
        let last = |room| drawn(&named, room).pop().unwrap_or_default();
        assert_eq!(last(62), format!("  then{}Dec 3{}now", " ".repeat(20), " ".repeat(27)));
        assert_eq!(
            (last(33), drawn(&named, 33).len()),
            (format!("  then{}Dec 3{}now", " ".repeat(8), " ".repeat(10)), 6)
        );
        assert_eq!((last(20), drawn(&named, 20).len()), ("  most on Dec 3: 7".to_owned(), 7));
        let first = Chart { values: vec![7, 1, 1, 1], ..named };
        assert_eq!(drawn(&first, 60).len(), 6, "the first one has its name already");
    }
}
