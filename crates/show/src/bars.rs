use unicode_width::UnicodeWidthStr as _;

use std::fmt;

use crate::style::Tone;
use crate::words::{Line, Words};

/// Numbers side by side, each as a bar as high as it is to the largest.
#[derive(Debug, Clone)]
pub struct Bars<'a>(pub &'a [u64]);

/// The same over a few lines, as wide as there is room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chart {
    /// How high each bar is.
    pub values: Vec<u64>,
    /// What is under the first one.
    pub first: Words,
    /// What is under the last one.
    pub last: Words,
}

const HEIGHTS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

impl fmt::Display for Bars<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let most = self.0.iter().copied().max().unwrap_or(0).max(1);
        // What is more than nothing is higher than nothing.
        let height = |n: &u64| usize::try_from(n.saturating_mul(7).div_ceil(most)).unwrap_or(0);
        self.0.iter().filter_map(|n| HEIGHTS.get(height(n))).try_for_each(|bar| write!(f, "{bar}"))
    }
}

impl Chart {
    /// How many lines the highest bar takes.
    const TALL: usize = 5;
    /// The most columns from one bar to the next.
    const STEP: usize = 4;

    /// The columns it takes with a blank between its bars.
    pub(crate) fn least(&self) -> usize {
        let dates = self.first.text().width() + self.last.text().width() + 1;
        (self.values.len() * 2).saturating_sub(1).max(dates)
    }

    /// Its lines, of which none is wider than so many columns, as far as there is one for each bar.
    pub(crate) fn lines(&self, room: usize) -> Vec<Line> {
        let step = (room / self.values.len().max(1)).clamp(1, Self::STEP);
        // Bars with a blank between them, once there is room for one.
        let (bar, gap) = if step > 1 { (step - 1, 1) } else { (1, 0) };
        let most = self.values.iter().copied().max().unwrap_or(0).max(1);
        let full = u64::try_from(Self::TALL * HEIGHTS.len()).unwrap_or(u64::MAX);
        let parts = |n: u64| usize::try_from(n.saturating_mul(full).div_ceil(most)).unwrap_or(0);
        let row = |row: usize| {
            self.values.iter().enumerate().fold(Line::default(), |line, (nth, value)| {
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
        let wide = (self.values.len() * step).saturating_sub(gap);
        let (first, last) = (Line::from(self.first.clone()), Line::from(self.last.clone()));
        let between = wide.saturating_sub(first.width() + last.width()).max(1);
        let under = first.and(" ".repeat(between)).then(last);
        (0..Self::TALL).rev().map(row).chain([under]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Bars, Chart};
    use crate::Screen;

    #[test]
    fn the_largest_is_highest_and_little_is_more_than_nothing() {
        assert_eq!(Bars(&[0, 1, 50, 100]).to_string(), "▁▂▅█");
        assert_eq!((Bars(&[0, 0]).to_string(), Bars(&[]).to_string()), ("▁▁".to_owned(), String::new()));
    }

    #[test]
    fn a_chart_is_as_wide_as_there_is_room() {
        let chart = Chart { values: vec![0, 1, 20, 40], first: "then".into(), last: "now".into() };
        let drawn = |room| chart.lines(room).iter().map(|line| line.draw(&Screen::plain())).collect::<Vec<_>>();
        assert_eq!(drawn(4), ["   █", "   █", "  ▄█", "  ██", "▁▁██", "then now"]);
        assert_eq!(drawn(80).first().map(String::as_str), Some("            ███"));
        assert_eq!(drawn(80).last().map(String::as_str), Some("then        now"));
        assert!(Chart { values: Vec::new(), ..chart }.lines(0).iter().all(|line| line.width() <= 8));
    }
}
