mod chart;

use std::fmt;

pub use chart::{Chart, Join};

/// Numbers side by side, each as a bar as high as it is to the largest.
#[derive(Debug, Clone)]
pub struct Bars<'a>(pub &'a [u64]);

const HEIGHTS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

impl fmt::Display for Bars<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let most = self.0.iter().copied().max().unwrap_or(0).max(1);
        // What is more than nothing is higher than nothing.
        let height = |n: &u64| usize::try_from(n.saturating_mul(7).div_ceil(most)).unwrap_or(0);
        self.0.iter().filter_map(|n| HEIGHTS.get(height(n))).try_for_each(|bar| write!(f, "{bar}"))
    }
}

#[cfg(test)]
mod tests {
    use super::Bars;

    #[test]
    fn the_largest_is_highest_and_little_is_more_than_nothing() {
        assert_eq!(Bars(&[0, 1, 50, 100]).to_string(), "▁▂▅█");
        assert_eq!((Bars(&[0, 0]).to_string(), Bars(&[]).to_string()), ("▁▁".to_owned(), String::new()));
    }
}
