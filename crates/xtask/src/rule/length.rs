use super::Rule;
use crate::repo::Repo;

/// A Rust file stays short enough to read in one go. Its docs are not counted, so none are left out for it, and a file
/// a program wrote is read by nobody.
pub struct Length;

impl Length {
    const LINES: usize = 200;

    /// Whether a line is one of its docs.
    fn told(line: &str) -> bool {
        let line = line.trim_start();
        line.starts_with("///") || line.starts_with("//!")
    }
}

impl Rule for Length {
    const NAME: &'static str = "length";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let count = repo
            .ending(".rs")
            .filter(|(name, _)| !name.contains("/generated/"))
            .map(|(name, text)| (name, text.lines().filter(|line| !Self::told(line)).count()));
        let long = count.filter(|(_, lines)| *lines > Self::LINES);
        long.map(|(name, lines)| (name.to_owned(), format!("{lines} lines, split it at {}", Self::LINES))).collect()
    }
}
